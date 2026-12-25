//! Kit rows VA1-VA3: the host vault paths that ask `Context::in_person()` (`person()` and `leasing()` without a run profile)
//! refuse an AI seat (actor person, initiator AI) before the inner is reached; a plain person reaches it.
#![cfg(feature = "fake")]

use std::cell::Cell;
use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName, Stamped};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_interfaces::vault::{
    AccessName, EntryMeta, Granted, HostParts, HostVaultAccess, Lease, NewEntry, Purpose, RunAsk,
    SecretField, VaultAccess, VaultDenied, VaultSettings,
};
use fs_kernel_types::{CheckedName as _, Clock, ObjectId, ProviderName, Secret, SecretId, Utc};

/// Counts what reaches it (`lease` and `change_way`); every other method refuses.
#[derive(Default)]
struct Inner(Cell<u32>);

#[async_trait(?Send)]
impl VaultAccess for Inner {
    async fn lease(&self, _: &SecretId, _: &Purpose, _: &Stamped) -> Result<Lease, VaultDenied> {
        self.0.set(self.0.get() + 1);
        Err(VaultDenied::no_access())
    }

    async fn change_way(&self, _: &Stamped) -> Result<(), VaultDenied> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }

    async fn show_once(&self, _: &SecretId, _: &Stamped) -> Result<Secret<Vec<u8>>, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn input(&self, _: &NewEntry, _: &Stamped) -> Result<SecretField, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn generate(&self, _: &NewEntry, _: u16, _: &Stamped) -> Result<SecretId, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn rotate(&self, _: &SecretId, _: &Stamped) -> Result<SecretField, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn confirm(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn cancel_rotate(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn disable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn enable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn forget(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn meta(&self, _: &SecretId, _: &Stamped) -> Result<EntryMeta, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn list(&self, _: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn allow(&self, _: &SecretId, _: &AccessName, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn claim_input(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }
}

struct NoRuns;

impl Decide<RunAsk<'_>> for NoRuns {
    type Yes = Granted;
    type No = VaultDenied;

    fn decide(&self, _: &RunAsk<'_>) -> Ruling<Granted, VaultDenied> {
        Ruling::No(VaultDenied::no_access())
    }
}

struct Noon;

impl Clock for Noon {
    fn now(&self) -> Utc {
        Utc::from_millis(1_800_000_000_000)
    }
}

fn host(inner: Rc<Inner>) -> HostVaultAccess {
    HostVaultAccess::new(
        inner,
        HostParts {
            runner: ProviderName::parse("fs-module-broadcast").expect("a provider"),
            permits: Rc::new(NoRuns),
            window: VaultSettings::standard().window(),
            clock: Rc::new(Noon),
        },
    )
}

fn stamp(who: Context) -> Stamped {
    Command::new(
        KindName::parse("Entry").expect("a kind"),
        "Update",
        &CommandKey::parse("vault.use").expect("a command key"),
    )
    .stamped_by_connection(who, Utc::from_millis(1_800_000_000_000))
}

fn seat() -> Context {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn id() -> SecretId {
    SecretId::new(ObjectId([1; 16]))
}

fn purpose() -> Purpose {
    Purpose::parse("deploy.broadcast-start").expect("a purpose")
}

#[test]
fn va1_person_path_refuses_an_ai_seat_and_lets_a_person_through() {
    let inner = Rc::new(Inner::default());
    let host = host(Rc::clone(&inner));
    let refused = futures::executor::block_on(host.change_way(&stamp(seat().as_ai())));
    assert_eq!(refused.err(), Some(VaultDenied::no_access()));
    assert_eq!(inner.0.get(), 0, "the AI seat never reached the inner");
    assert!(futures::executor::block_on(host.change_way(&stamp(seat()))).is_ok());
    assert_eq!(inner.0.get(), 1);
}

#[test]
fn va2_leasing_without_a_run_profile_refuses_an_ai_seat() {
    let inner = Rc::new(Inner::default());
    let host = host(Rc::clone(&inner));
    let refused =
        futures::executor::block_on(host.lease(&id(), &purpose(), &stamp(seat().as_ai())));
    assert!(refused.is_err());
    assert_eq!(inner.0.get(), 0, "the AI seat never reached the inner");
}

#[test]
fn va3_leasing_without_a_run_profile_lets_a_person_reach_the_inner() {
    let inner = Rc::new(Inner::default());
    let host = host(Rc::clone(&inner));
    let _ = futures::executor::block_on(host.lease(&id(), &purpose(), &stamp(seat())));
    assert_eq!(inner.0.get(), 1, "a plain person reached the inner");
}
