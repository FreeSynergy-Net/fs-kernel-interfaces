//! Mutants of the vault access kit: each breaks ONE rule and the kit must turn red on it.
//! Pattern: Decorator (a loose host around the real access) and Strategy (`FakeFlaw`). Red when a mutant passes.
#![cfg(feature = "conformance")]

use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_interfaces::vault::conformance::{
    FakeFixture, FakeFlaw, OpenVault, VaultFixture, VaultWorld, run_vault_access_conformance,
};
use fs_kernel_interfaces::vault::{
    AccessName, EntryMeta, HostParts, Lease, NewEntry, Purpose, RunAsk, SecretField, VaultAccess,
    VaultDenied, VaultRoot,
};
use fs_kernel_types::{Secret, SecretId};

fn red_on(report: &fs_kernel_fixture_kit::Report, prefix: &str) -> bool {
    report
        .failures()
        .iter()
        .any(|f| f.rule().as_str().starts_with(prefix))
}

#[test]
fn every_flawed_vault_turns_a_row_red() {
    for (flaw, prefix) in [
        (FakeFlaw::NotYetOpens, "K7"),
        (FakeFlaw::RunsWithIgnored, "K3"),
        (FakeFlaw::SecondIntroduceAllowed, "K12"),
        (FakeFlaw::LeaseLifeIgnored, "K9"),
        (FakeFlaw::RunnerMayAllow, "K6"),
        (FakeFlaw::NotYetNamesKind, "K7"),
        (FakeFlaw::ClaimIgnoresTarget, "K14"),
        (FakeFlaw::ClaimNotSingleUse, "K14"),
    ] {
        let report = run_vault_access_conformance(&FakeFixture::with_flaw(flaw));
        assert!(
            red_on(&report, prefix),
            "{flaw:?} was not caught by {prefix}: {:#?}",
            report.failures()
        );
    }
}

/// How a loose host breaks the stamp rules.
#[derive(Clone, Copy)]
enum Loose {
    /// No stamp check at all.
    NoCheck,
    /// `in_person()` replaced by "the actor is a person" (a run on a person's seat passes).
    ActorIsPerson,
    /// The stamp window ignored.
    NoWindow,
    /// Leasing needs no permit line.
    NoPermit,
    /// A not-yet of the permit store counts as yes.
    NotYetIsYes,
}

struct LooseHost {
    inner: Rc<dyn VaultAccess>,
    how: Loose,
    parts: HostParts,
}

impl LooseHost {
    fn person_ok(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        let ok = match self.how {
            Loose::NoCheck => true,
            Loose::ActorIsPerson => {
                stamped.who().actor() == fs_kernel_interfaces::module::Actor::Person
            }
            Loose::NoWindow | Loose::NoPermit | Loose::NotYetIsYes => stamped.who().in_person(),
        };
        if ok {
            Ok(())
        } else {
            Err(VaultDenied::no_access())
        }
    }

    fn lease_ok(&self, stamped: &Stamped) -> Result<(), VaultDenied> {
        match self.how {
            Loose::NoCheck | Loose::NoWindow | Loose::NoPermit => Ok(()),
            Loose::ActorIsPerson => self.person_ok(stamped),
            Loose::NotYetIsYes => match stamped.profile() {
                Some(run) => match self
                    .parts
                    .permits
                    .decide(&RunAsk::new(run, &self.parts.runner))
                {
                    Ruling::Yes(_) | Ruling::NotYet(_) => Ok(()),
                    _ => Err(VaultDenied::no_access()),
                },
                None => self.person_ok(stamped),
            },
        }
    }
}

#[async_trait(?Send)]
impl VaultAccess for LooseHost {
    async fn lease(&self, id: &SecretId, p: &Purpose, s: &Stamped) -> Result<Lease, VaultDenied> {
        self.lease_ok(s)?;
        self.inner.lease(id, p, s).await
    }
    async fn show_once(&self, id: &SecretId, s: &Stamped) -> Result<Secret<Vec<u8>>, VaultDenied> {
        self.person_ok(s)?;
        self.inner.show_once(id, s).await
    }
    async fn input(&self, e: &NewEntry, s: &Stamped) -> Result<SecretField, VaultDenied> {
        self.person_ok(s)?;
        self.inner.input(e, s).await
    }
    async fn generate(&self, e: &NewEntry, b: u16, s: &Stamped) -> Result<SecretId, VaultDenied> {
        self.person_ok(s)?;
        self.inner.generate(e, b, s).await
    }
    async fn rotate(&self, id: &SecretId, s: &Stamped) -> Result<SecretField, VaultDenied> {
        self.person_ok(s)?;
        self.inner.rotate(id, s).await
    }
    async fn confirm(&self, id: &SecretId, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.confirm(id, s).await
    }
    async fn cancel_rotate(&self, id: &SecretId, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.cancel_rotate(id, s).await
    }
    async fn disable(&self, id: &SecretId, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.disable(id, s).await
    }
    async fn enable(&self, id: &SecretId, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.enable(id, s).await
    }
    async fn forget(&self, id: &SecretId, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.forget(id, s).await
    }
    async fn meta(&self, id: &SecretId, s: &Stamped) -> Result<EntryMeta, VaultDenied> {
        self.person_ok(s)?;
        self.inner.meta(id, s).await
    }
    async fn list(&self, s: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        self.person_ok(s)?;
        self.inner.list(s).await
    }
    async fn allow(&self, id: &SecretId, a: &AccessName, s: &Stamped) -> Result<(), VaultDenied> {
        self.person_ok(s)?;
        self.inner.allow(id, a, s).await
    }
}

/// A fixture whose host is loose in one way.
struct LooseFixture(Loose);

impl VaultFixture for LooseFixture {
    fn open(&self, world: &VaultWorld) -> OpenVault {
        FakeFixture::default().open(world)
    }

    fn host(&self, inner: Rc<dyn VaultAccess>, parts: HostParts) -> Rc<dyn VaultAccess> {
        Rc::new(LooseHost {
            inner,
            how: self.0,
            parts,
        })
    }
}

#[test]
fn every_loose_host_turns_a_row_red() {
    for (how, prefix, name) in [
        (Loose::NoCheck, "K4", "no stamp check"),
        (Loose::ActorIsPerson, "K4", "actor is person"),
        (Loose::NoWindow, "K13", "window ignored"),
        (Loose::NoPermit, "K5", "no permit line"),
        (Loose::NotYetIsYes, "K5", "not-yet counts as yes"),
    ] {
        let report = run_vault_access_conformance(&LooseFixture(how));
        assert!(
            red_on(&report, prefix),
            "{name} was not caught by {prefix}: {:#?}",
            report.failures()
        );
    }
}

#[allow(dead_code)]
fn _roots_are_dyn(_: Rc<dyn VaultRoot>) {}
