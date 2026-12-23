//! `ChangeWay` (the password of the vault itself) is a power of the management field ONLY, and a door without it answers `no-access`.
//! Pattern: Conformance kit - one row per kind of access; the default method refuses.

use std::cell::Cell;
use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_interfaces::vault::conformance::{Sender, sender_stamp};
use fs_kernel_interfaces::vault::{
    AccessKinds, HostParts, HostVaultAccess, NoVaultAccess, RunAsk, VaultAccess, VaultAction,
    VaultDenied, VaultSettings,
};
use fs_kernel_interfaces::vault::{AccessName, EntryMeta, Lease, NewEntry, Purpose, SecretField};
use fs_kernel_interfaces::vault::{Granted, StampClock};
use fs_kernel_types::{CheckedName as _, ProviderName, Secret, SecretId, Utc};

fn may(kind: &str, package: &str, part: &str) -> bool {
    AccessKinds::standard(VaultSettings::standard())
        .parse_spec(kind, package, part)
        .expect("a kind")
        .may(VaultAction::ChangeWay)
}

#[test]
fn only_the_management_field_may_change_the_way() {
    assert!(may("person-field", "fs-vaults", "vault-list"));
    assert!(!may("person-field", "fs-broadcast", "stream-key"));
    assert!(!may("runner", "fs-module-broadcast", ""));
}

#[test]
fn the_wire_word_is_change_way_and_a_door_without_the_power_says_no_access() {
    assert_eq!(VaultAction::ChangeWay.word().as_str(), "change-way");
    let stamp = fs_kernel_interfaces::vault::conformance::sender_stamp(
        fs_kernel_interfaces::vault::conformance::Sender::Person,
        fs_kernel_types::Utc::from_millis(0),
    );
    let answer = futures::executor::block_on(NoVaultAccess.change_way(&stamp));
    assert_eq!(answer.err(), Some(VaultDenied::no_access()));
}

/// An access that counts what reaches it: every method counts one and answers `no-access`, `change_way` answers yes.
#[derive(Default)]
struct Counting(Cell<u32>);

impl Counting {
    fn hit<T>(&self) -> Result<T, VaultDenied> {
        self.0.set(self.0.get() + 1);
        Err(VaultDenied::no_access())
    }
}

#[async_trait(?Send)]
impl VaultAccess for Counting {
    async fn lease(&self, _: &SecretId, _: &Purpose, _: &Stamped) -> Result<Lease, VaultDenied> {
        self.hit()
    }

    async fn show_once(&self, _: &SecretId, _: &Stamped) -> Result<Secret<Vec<u8>>, VaultDenied> {
        self.hit()
    }

    async fn input(&self, _: &NewEntry, _: &Stamped) -> Result<SecretField, VaultDenied> {
        self.hit()
    }

    async fn generate(&self, _: &NewEntry, _: u16, _: &Stamped) -> Result<SecretId, VaultDenied> {
        self.hit()
    }

    async fn rotate(&self, _: &SecretId, _: &Stamped) -> Result<SecretField, VaultDenied> {
        self.hit()
    }

    async fn confirm(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn cancel_rotate(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn disable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn enable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn forget(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn meta(&self, _: &SecretId, _: &Stamped) -> Result<EntryMeta, VaultDenied> {
        self.hit()
    }

    async fn list(&self, _: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        self.hit()
    }

    async fn allow(&self, _: &SecretId, _: &AccessName, _: &Stamped) -> Result<(), VaultDenied> {
        self.hit()
    }

    async fn change_way(&self, _: &Stamped) -> Result<(), VaultDenied> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }

    async fn claim_input(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

/// No run is ever permitted here: only the person path is under test.
struct NoRuns;

impl Decide<RunAsk<'_>> for NoRuns {
    type Yes = Granted;
    type No = VaultDenied;

    fn decide(&self, _: &RunAsk<'_>) -> Ruling<Granted, VaultDenied> {
        Ruling::No(VaultDenied::no_access())
    }
}

struct Noon;

impl StampClock for Noon {
    fn now(&self) -> Utc {
        Utc::from_millis(1_800_000_000_000)
    }
}

fn host(inner: Rc<Counting>) -> Rc<dyn VaultAccess> {
    Rc::new(HostVaultAccess::new(
        inner,
        HostParts {
            runner: ProviderName::parse("fs-module-broadcast").expect("a provider"),
            permits: Rc::new(NoRuns),
            window: VaultSettings::standard().window(),
            clock: Rc::new(Noon),
        },
    ))
}

#[test]
fn the_host_forwards_change_way_for_a_person_and_refuses_a_run_and_a_bot_before_the_inner() {
    let inner = Rc::new(Counting::default());
    let host = host(Rc::clone(&inner));
    let at = Utc::from_millis(1_800_000_000_000);
    let person = futures::executor::block_on(host.change_way(&sender_stamp(Sender::Person, at)));
    assert!(person.is_ok(), "a person's stamp reaches the inner");
    assert_eq!(inner.0.get(), 1);
    for who in [Sender::Run, Sender::Bot] {
        let refused = futures::executor::block_on(host.change_way(&sender_stamp(who, at)));
        assert_eq!(refused.err(), Some(VaultDenied::no_access()), "{who:?}");
    }
    assert_eq!(inner.0.get(), 1, "a run or a bot never reached the inner");
}

#[test]
fn the_host_decorator_forwards_every_method_of_the_access() {
    use fs_kernel_interfaces::vault::{EntryKind, EntryLabel};
    let inner = Rc::new(Counting::default());
    let host = host(Rc::clone(&inner));
    let stamp = sender_stamp(Sender::Person, Utc::from_millis(1_800_000_000_000));
    let id = SecretId::new(fs_kernel_types::ObjectId([1; 16]));
    let entry = NewEntry::new(
        EntryKind::parse("stream-key").expect("a kind"),
        EntryLabel::parse("a key").expect("a label"),
    );
    let door = AccessName::parse("runner:fs-module-broadcast").expect("a name");
    let purpose = Purpose::parse("deploy.broadcast-start").expect("a purpose");
    futures::executor::block_on(async {
        let _ = host.lease(&id, &purpose, &stamp).await;
        let _ = host.show_once(&id, &stamp).await;
        let _ = host.input(&entry, &stamp).await;
        let _ = host.generate(&entry, 8, &stamp).await;
        let _ = host.rotate(&id, &stamp).await;
        let _ = host.confirm(&id, &stamp).await;
        let _ = host.cancel_rotate(&id, &stamp).await;
        let _ = host.disable(&id, &stamp).await;
        let _ = host.enable(&id, &stamp).await;
        let _ = host.forget(&id, &stamp).await;
        let _ = host.meta(&id, &stamp).await;
        let _ = host.list(&stamp).await;
        let _ = host.allow(&id, &door, &stamp).await;
        let _ = host.change_way(&stamp).await;
        let _ = host.claim_input(&id, &stamp).await;
    });
    assert_eq!(
        usize::try_from(inner.0.get()).ok(),
        Some(VaultAction::ALL.len()),
        "one call per action reached the inner: a method the decorator does not forward is dead"
    );
}
