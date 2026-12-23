//! Rows K4, K5, K13: what the host decorator answers from the stamp, before anything crosses the socket.
//!
//! Pattern: Template Method (rows over a fresh vault each, the decorator of the fixture around a real access).

use fs_kernel_types::CheckedName;
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::ProviderName;

use super::fake::entry_id;
use super::fixture::{Report, VaultFixture};
use super::run::{Env, Permit, attempt, now, refused};
use super::world::{Sender, sender_stamp};
use crate::object::ProfileRef;
use crate::vault::{
    AccessName, EntryKind, EntryLabel, NewEntry, Purpose, VaultReason, VaultSettings,
};
use std::rc::Rc;

const MANAGER: (&str, &str, &str) = ("person-field", "fs-vaults", "vault-list");
const BROADCAST: (&str, &str, &str) = ("runner", "fs-module-broadcast", "");

fn new_entry() -> NewEntry {
    NewEntry {
        kind: EntryKind::parse("stream-key").expect("a kind"),
        label: EntryLabel::parse("a new key").expect("a label"),
        target: None,
    }
}

fn purpose() -> Purpose {
    Purpose::parse("deploy.broadcast-start").expect("a purpose")
}

pub(super) fn run(fixture: &dyn VaultFixture, report: &mut Report) {
    k4_person_work(fixture, report);
    k5_lease(fixture, report);
    k5_unreadable_permit(fixture, report);
    k13_old_stamp(fixture, report);
}

fn k4_person_work(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let (e1, e2) = (entry_id(1), entry_id(2));
    let name = AccessName::parse("runner:fs-module-broadcast").expect("a name");
    for who in [Sender::Bot, Sender::Run] {
        let stamp = sender_stamp(who, now());
        let rule = format!("K4.{who:?}-gets-no-person-work");
        let got = attempt(report, &rule, async {
            let access = env.host(
                env.access(MANAGER.0, MANAGER.1, MANAGER.2).await?,
                "fs-module-broadcast",
                None,
            );
            let all = [
                access.show_once(&e1, &stamp).await.map(|_| ()),
                access.input(&new_entry(), &stamp).await.map(|_| ()),
                access.generate(&new_entry(), 8, &stamp).await.map(|_| ()),
                access.rotate(&e1, &stamp).await.map(|_| ()),
                access.confirm(&e1, &stamp).await,
                access.cancel_rotate(&e1, &stamp).await,
                access.disable(&e1, &stamp).await,
                access.enable(&e1, &stamp).await,
                access.forget(&e1, &stamp).await,
                access.meta(&e1, &stamp).await.map(|_| ()),
                access.list(&stamp).await.map(|_| ()),
                access.allow(&e2, &name, &stamp).await,
                access.change_way(&stamp).await,
                access.claim_input(&e1, &stamp).await,
            ];
            Ok::<_, crate::vault::VaultDenied>(
                all.iter()
                    .all(|r| matches!(r, Err(d) if d.reason() == VaultReason::NoAccess)),
            )
        });
        report.ensure(matches!(got, Some(Ok(true))), &rule);
    }
    let rule = "K4.a-person-in-person-works (positive)";
    let stamp = sender_stamp(Sender::Person, now());
    let got = attempt(report, rule, async {
        let access = env.host(
            env.access(MANAGER.0, MANAGER.1, MANAGER.2).await?,
            "fs-module-broadcast",
            None,
        );
        access.input(&new_entry(), &stamp).await?;
        access.list(&stamp).await.map(|_| ())
    });
    report.ensure(matches!(got, Some(Ok(()))), rule);
}

fn k5_lease(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let e1 = entry_id(1);
    let line = Some((
        ProfileRef::named("sealed").expect("a profile"),
        ProviderName::parse("fs-module-broadcast").expect("a provider"),
    ));
    for (rule, who, permit, expect_ok) in [
        (
            "K5.a-run-without-a-permit-line-is-refused",
            Sender::Run,
            None,
            false,
        ),
        (
            "K5.a-run-with-the-line-may-lease (positive)",
            Sender::Run,
            line.clone(),
            true,
        ),
        (
            "K5.a-bot-without-a-run-is-refused-even-with-a-line",
            Sender::Bot,
            line.clone(),
            false,
        ),
        (
            "K5.a-person-in-person-may-lease (positive)",
            Sender::Person,
            None,
            true,
        ),
    ] {
        let stamp = sender_stamp(who, now());
        let got = attempt(report, rule, async {
            let access = env.host(
                env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?,
                "fs-module-broadcast",
                permit,
            );
            access.lease(&e1, &purpose(), &stamp).await.map(|_| ())
        });
        let ok = if expect_ok {
            matches!(got, Some(Ok(())))
        } else {
            refused(got, VaultReason::NoAccess)
        };
        report.ensure(ok, rule);
    }
}

/// A permit store that cannot read its profile says not-yet: the lease stays closed (only `granted()` opens).
fn k5_unreadable_permit(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let rule = "K5.a-permit-store-that-cannot-read-never-opens";
    let stamp = sender_stamp(Sender::Run, now());
    let got = attempt(report, rule, async {
        let inner = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        let access = env.host_with(inner, "fs-module-broadcast", Rc::new(Permit::unreadable()));
        access
            .lease(&entry_id(1), &purpose(), &stamp)
            .await
            .map(|_| ())
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
}

fn k13_old_stamp(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let e1 = entry_id(1);
    let window =
        i64::try_from(VaultSettings::standard().window().length().as_millis()).unwrap_or(i64::MAX);
    for (rule, age, expect_ok) in [
        (
            "K13.a-stamp-older-than-the-window-is-refused",
            window + 1_000,
            false,
        ),
        ("K13.a-fresh-stamp-passes (positive)", window - 1_000, true),
    ] {
        let stamp = sender_stamp(Sender::Person, Utc::from_millis(now().millis() - age));
        let got = attempt(report, rule, async {
            let access = env.host(
                env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?,
                "fs-module-broadcast",
                None,
            );
            access.lease(&e1, &purpose(), &stamp).await.map(|_| ())
        });
        let ok = if expect_ok {
            matches!(got, Some(Ok(())))
        } else {
            refused(got, VaultReason::NoAccess)
        };
        report.ensure(ok, rule);
    }
}
