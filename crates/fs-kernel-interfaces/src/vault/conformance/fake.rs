//! The fake vault: the reference that passes every row, and the flaws that must turn one red.
//!
//! Pattern: Fake (test double) + Strategy (a [`FakeFlaw`] breaks ONE rule). The rules here ([`FakeRules`]) are the service-side `VaultRules`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_decision::{Decide, NeedKey, Needed, Pending, Ruling};
use fs_kernel_types::CheckedName;
use fs_kernel_types::SecretId;

use super::fake_access::FakeAccess;
use super::fake_state::{State, StoredEntry};
use super::fixture::{OpenVault, VaultFixture, VaultWorld};
use crate::vault::{
    AccessKind, Granted, VaultAccess, VaultAction, VaultAsk, VaultDenied, VaultReason, VaultRoot,
    consent_needed,
};
use crate::vault_capnp::EntryState;

/// Pattern: Strategy - the ONE rule a fake vault breaks. Each is a mutant the rows must catch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FakeFlaw {
    /// A correct vault.
    #[default]
    None,
    /// `granted()` replaced by "not No": a not-yet opens (K2).
    NotYetOpens,
    /// The `runs_with` check removed (K3).
    RunsWithIgnored,
    /// The second-`introduce` check removed (K12).
    SecondIntroduceAllowed,
    /// The life of a lease ignored (K9).
    LeaseLifeIgnored,
    /// Consent writable by a runner (K6).
    RunnerMayAllow,
    /// The not-yet names the entry kind (K7).
    NotYetNamesKind,
    /// A claim by a door that is not the entry's target works (K14).
    ClaimIgnoresTarget,
    /// An entry stays claimable after the claim, and a cancel works after the claim (K14).
    ClaimNotSingleUse,
}

/// Pattern: Specification - the service-side rules of the fake: action x entry facts x access kind x stored consent.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeRules {
    flaw: FakeFlaw,
}

impl FakeRules {
    /// Rules with `flaw`.
    #[must_use]
    pub fn with_flaw(flaw: FakeFlaw) -> Self {
        Self { flaw }
    }

    fn pending(self, ask: &VaultAsk<'_>) -> Pending {
        if self.flaw == FakeFlaw::NotYetNamesKind {
            let word = ask.entry.kind.as_str().replace('-', "");
            if let Ok(key) = NeedKey::parse(&format!("vault.consent.{word}")) {
                return Pending::missing(Needed::of(key));
            }
        }
        consent_needed()
    }
}

impl Decide<VaultAsk<'_>> for FakeRules {
    type Yes = Granted;
    type No = VaultDenied;

    fn decide(&self, ask: &VaultAsk<'_>) -> Ruling<Granted, VaultDenied> {
        let no = || Ruling::No(VaultDenied::no_access());
        if ask.action == VaultAction::Allow
            && self.flaw == FakeFlaw::RunnerMayAllow
            && ask.access.key() == "runner"
        {
            return Ruling::Yes(Granted::by_rules());
        }
        if !ask.access.may(ask.action) {
            return no();
        }
        let live = matches!(ask.entry.state, EntryState::Active | EntryState::Rotating);
        if ask.action == VaultAction::ShowOnce && ask.entry.state != EntryState::Active {
            return no();
        }
        if ask.action != VaultAction::Lease {
            return Ruling::Yes(Granted::by_rules());
        }
        let runs = ask.access.runs_with().contains(&ask.entry.kind);
        if !live || (!runs && self.flaw != FakeFlaw::RunsWithIgnored) {
            return no();
        }
        let agreed = ask
            .access
            .name()
            .is_some_and(|n| ask.entry.allowed.contains(n));
        if agreed {
            Ruling::Yes(Granted::by_rules())
        } else {
            Ruling::NotYet(self.pending(ask))
        }
    }
}

/// Pattern: Fake - a vault in memory: its state is shared by every connection, as a service's would be.
#[derive(Clone)]
pub struct FakeVault {
    state: Rc<RefCell<State>>,
    flaw: FakeFlaw,
}

impl FakeVault {
    /// A vault over `world` with `flaw`.
    #[must_use]
    pub fn new(world: &VaultWorld, flaw: FakeFlaw) -> Self {
        let entries = world
            .entries
            .iter()
            .map(|e| StoredEntry::from_world(e, &world.canary))
            .collect();
        let state = State {
            entries,
            runners: world.runners.clone(),
            fields: world.fields.clone(),
            locked: false,
            generation: 0,
        };
        Self {
            state: Rc::new(RefCell::new(state)),
            flaw,
        }
    }

    /// A new connection root to this vault.
    #[must_use]
    pub fn connection(&self) -> Rc<dyn VaultRoot> {
        Rc::new(FakeRoot {
            vault: self.clone(),
            introduced: Cell::new(false),
        })
    }

    /// Ends the life of every lease made so far.
    pub fn end_lease_life(&self) {
        self.state.borrow_mut().generation += 1;
    }

    pub(super) fn flaw(&self) -> FakeFlaw {
        self.flaw
    }

    pub(super) fn state(&self) -> Rc<RefCell<State>> {
        Rc::clone(&self.state)
    }
}

struct FakeRoot {
    vault: FakeVault,
    introduced: Cell<bool>,
}

#[async_trait(?Send)]
impl VaultRoot for FakeRoot {
    async fn introduce(&self, access: AccessKind) -> Result<Rc<dyn VaultAccess>, VaultDenied> {
        if self.vault.state.borrow().locked {
            return Err(VaultDenied::because(VaultReason::Locked));
        }
        if self.introduced.get() && self.vault.flaw != FakeFlaw::SecondIntroduceAllowed {
            return Err(VaultDenied::no_access());
        }
        let known = {
            let state = self.vault.state.borrow();
            state.resolve(&access)
        };
        let resolved = known.ok_or_else(VaultDenied::no_access)?;
        self.introduced.set(true);
        Ok(Rc::new(FakeAccess::new(self.vault.clone(), resolved)))
    }

    fn lock(&self) {
        self.vault.state.borrow_mut().locked = true;
    }
}

/// Pattern: Abstract Factory - the fake as its own fixture.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeFixture {
    flaw: FakeFlaw,
}

impl FakeFixture {
    /// A fixture whose vault has `flaw`.
    #[must_use]
    pub fn with_flaw(flaw: FakeFlaw) -> Self {
        Self { flaw }
    }
}

impl VaultFixture for FakeFixture {
    fn open(&self, world: &VaultWorld) -> OpenVault {
        let vault = FakeVault::new(world, self.flaw);
        let ender = vault.clone();
        let maker = vault.clone();
        OpenVault {
            root: vault.connection(),
            rules: Box::new(FakeRules::with_flaw(self.flaw)),
            end_lease_life: Box::new(move || ender.end_lease_life()),
            new_connection: Box::new(move || maker.connection()),
        }
    }
}

/// An id of the standard world.
#[must_use]
pub fn entry_id(n: u8) -> SecretId {
    SecretId::new(fs_kernel_types::ObjectId([n; 16]))
}
