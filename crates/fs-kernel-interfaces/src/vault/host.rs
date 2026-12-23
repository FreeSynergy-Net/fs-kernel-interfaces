//! The host side of a vault access: it answers from the stamp BEFORE anything crosses the socket.
//!
//! Pattern: Decorator (around a `VaultAccess`) - the vault service cannot hold a `Stamped` (it is made by the door of the host and is
//! never on the wire, review R1), so the host asks the stamp first: a person themselves for show once, input, management and
//! consent; a run (or anyone who is not a person) only with a line of the active permit profile; and never a stamp older than the
//! window (review R3: a kept stamp is no pass). Honest limit: it binds honest modules; the host is believed as far as `introduce`.

use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use fs_kernel_decision::Decide;
use fs_kernel_types::contract_name::ProviderName;
use fs_kernel_types::{Secret, SecretId, Utc};

use super::{
    AccessName, EntryMeta, Granted, Lease, NewEntry, Purpose, SecretField, StampWindow,
    VaultAccess, VaultDenied,
};
use crate::module::Initiator;
use crate::object::{ProfileRef, Stamped};

/// Pattern: Parameter Object - what is asked of the permit profile: may this run profile lease for this runner? `#[non_exhaustive]`.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct RunAsk<'a> {
    /// The profile of the run the stamp belongs to.
    pub run: &'a ProfileRef,
    /// The module instance the access belongs to.
    pub runner: &'a ProviderName,
}

impl<'a> RunAsk<'a> {
    /// The ask.
    #[must_use]
    pub fn new(run: &'a ProfileRef, runner: &'a ProviderName) -> Self {
        Self { run, runner }
    }
}

/// Pattern: Specification on the decision standard - what the active permit profile says about a run. Only `Ruling::granted` opens a
/// lease: a store that cannot read its profile answers not-yet or no, never yes, and `Nothing` is no line.
pub trait RunPermits: for<'a> Decide<RunAsk<'a>, Yes = Granted, No = VaultDenied> {}

impl<R> RunPermits for R where R: for<'a> Decide<RunAsk<'a>, Yes = Granted, No = VaultDenied> {}

/// Pattern: Strategy - the time "now" of the host, so a stamp's age can be judged (and tested).
pub trait StampClock {
    /// The instant now.
    fn now(&self) -> Utc;
}

/// Pattern: Strategy - the system clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl StampClock for SystemClock {
    fn now(&self) -> Utc {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        Utc::from_millis(i64::try_from(since).unwrap_or(i64::MAX))
    }
}

/// Pattern: Parameter Object - what the host decorator needs besides the access: whose access it is, the permit profile, the window, the clock.
#[derive(Clone)]
pub struct HostParts {
    /// The module instance this access belongs to.
    pub runner: ProviderName,
    /// The active permit profile.
    pub permits: Rc<dyn RunPermits>,
    /// How old a stamp may be.
    pub window: StampWindow,
    /// The host's clock.
    pub clock: Rc<dyn StampClock>,
}

/// Pattern: Decorator - answers from the [`Stamped`] first, then asks the access it wraps.
pub struct HostVaultAccess {
    inner: Rc<dyn VaultAccess>,
    parts: HostParts,
}

impl HostVaultAccess {
    /// The decorator around `inner`.
    #[must_use]
    pub fn new(inner: Rc<dyn VaultAccess>, parts: HostParts) -> Self {
        Self { inner, parts }
    }

    /// A stamp older than the window is no pass. A stamp from the future (a clock step) counts as fresh: the door made it.
    fn fresh(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        let age = self
            .parts
            .clock
            .now()
            .millis()
            .saturating_sub(stamped.at().millis());
        let window = i64::try_from(self.parts.window.length().as_millis()).unwrap_or(i64::MAX);
        if age > window {
            Err(VaultDenied::no_access())
        } else {
            Ok(())
        }
    }

    /// What only a person themselves may do: ONE sentence, `Context::in_person`.
    fn person(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.fresh(stamped)?;
        if stamped.who().in_person() {
            Ok(())
        } else {
            Err(VaultDenied::no_access())
        }
    }

    /// What a typed secret's claim needs: a person started it, themselves or through a run (a form submit served inside a run), as the
    /// door attested ([`Context::initiator`]). A run an AI started, a module's seat and a bot stay refused, and so does a door that
    /// could not tell.
    fn initiated_by_person(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.fresh(stamped)?;
        if stamped.who().initiator() == Initiator::Person {
            Ok(())
        } else {
            Err(VaultDenied::no_access())
        }
    }

    /// A lease: a person themselves, or a run with a line of the permit profile for this runner; any other sender is refused.
    fn leasing(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.fresh(stamped)?;
        let allowed = match stamped.profile() {
            Some(run) => self
                .parts
                .permits
                .decide(&RunAsk::new(run, &self.parts.runner))
                .granted()
                .is_some(),
            None => stamped.who().in_person(),
        };
        if allowed {
            Ok(())
        } else {
            Err(VaultDenied::no_access())
        }
    }
}

#[async_trait(?Send)]
impl VaultAccess for HostVaultAccess {
    async fn lease(
        &self,
        id: &SecretId,
        purpose: &Purpose,
        stamped: &Stamped,
    ) -> Result<Lease, VaultDenied> {
        self.leasing(stamped)?;
        self.inner.lease(id, purpose, stamped).await
    }

    async fn show_once(
        &self,
        id: &SecretId,
        stamped: &Stamped,
    ) -> Result<Secret<Vec<u8>>, VaultDenied> {
        self.person(stamped)?;
        self.inner.show_once(id, stamped).await
    }

    async fn input(&self, entry: &NewEntry, stamped: &Stamped) -> Result<SecretField, VaultDenied> {
        self.person(stamped)?;
        self.inner.input(entry, stamped).await
    }

    async fn generate(
        &self,
        entry: &NewEntry,
        bytes: u16,
        stamped: &Stamped,
    ) -> Result<SecretId, VaultDenied> {
        self.person(stamped)?;
        self.inner.generate(entry, bytes, stamped).await
    }

    async fn rotate(&self, id: &SecretId, stamped: &Stamped) -> Result<SecretField, VaultDenied> {
        self.person(stamped)?;
        self.inner.rotate(id, stamped).await
    }

    async fn confirm(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.confirm(id, stamped).await
    }

    async fn cancel_rotate(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.cancel_rotate(id, stamped).await
    }

    async fn disable(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.disable(id, stamped).await
    }

    async fn enable(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.enable(id, stamped).await
    }

    async fn forget(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.forget(id, stamped).await
    }

    async fn meta(&self, id: &SecretId, stamped: &Stamped) -> Result<EntryMeta, VaultDenied> {
        self.person(stamped)?;
        self.inner.meta(id, stamped).await
    }

    async fn list(&self, stamped: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        self.person(stamped)?;
        self.inner.list(stamped).await
    }

    async fn allow(
        &self,
        id: &SecretId,
        access: &AccessName,
        stamped: &Stamped,
    ) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.allow(id, access, stamped).await
    }

    async fn change_way(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        self.person(stamped)?;
        self.inner.change_way(stamped).await
    }

    async fn claim_input(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        // Only a command a person started claims: a run an AI started, a module seat or a bot never does.
        self.initiated_by_person(stamped)?;
        self.inner.claim_input(id, stamped).await
    }
}
