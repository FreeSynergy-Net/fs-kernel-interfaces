//! Rows K1, K2, K3, K6, K7, K12: what the vault service decides.
//!
//! Pattern: Template Method (rows over a fresh vault each).

use fs_kernel_decision::Ruling;
use fs_kernel_types::CheckedName;

use super::fake::entry_id;
use super::fixture::{Report, VaultFixture};
use super::run::{Env, attempt, now, refused};
use super::world::{Sender, sender_stamp};
use crate::vault::{
    AccessKinds, AccessName, EntryFacts, EntryKind, NewEntry, Purpose, VAULT_CONSENT, VaultAction,
    VaultAsk, VaultReason, VaultSettings,
};
use crate::vault_capnp::EntryState;

const BROADCAST: (&str, &str, &str) = ("runner", "fs-module-broadcast", "");
const MANAGER: (&str, &str, &str) = ("person-field", "fs-vaults", "vault-list");
const PLAIN: (&str, &str, &str) = ("person-field", "fs-broadcast", "stream-key");

fn purpose() -> Purpose {
    Purpose::parse("deploy.broadcast-start").expect("a purpose")
}

fn new_entry() -> NewEntry {
    NewEntry {
        kind: EntryKind::parse("stream-key").expect("a kind"),
        label: crate::vault::EntryLabel::parse("a new key").expect("a label"),
        target: None,
    }
}

pub(super) fn run(fixture: &dyn VaultFixture, report: &mut Report) {
    k2_rules_and_not_yet(fixture, report);
    k3_kinds(fixture, report);
    k6_k7_consent(fixture, report);
    k12_connection(fixture, report);
}

fn k2_rules_and_not_yet(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stream = EntryKind::parse("stream-key").expect("a kind");
    let kinds = AccessKinds::standard(VaultSettings::standard());
    let runner = kinds
        .parse_spec(BROADCAST.0, BROADCAST.1, BROADCAST.2)
        .expect("a runner")
        .resolved(vec![stream.clone()]);
    let facts = |allowed: &[&str]| EntryFacts {
        kind: stream.clone(),
        state: EntryState::Active,
        allowed: allowed
            .iter()
            .map(|a| AccessName::parse(a).expect("a name"))
            .collect(),
    };
    let agreed = facts(&["runner:fs-module-broadcast"]);
    let open = facts(&[]);
    let yes = env
        .open
        .rules
        .decide(&VaultAsk::new(VaultAction::Lease, &agreed, &runner));
    report.ensure(matches!(yes, Ruling::Yes(_)), "K2.rules-yes-with-consent");
    let waits = env
        .open
        .rules
        .decide(&VaultAsk::new(VaultAction::Lease, &open, &runner));
    let shape = matches!(&waits, Ruling::NotYet(p) if {
        let (until, missing) = p.wake();
        until.is_none() && missing.len() == 1 && missing[0].key() == Some(&VAULT_CONSENT)
    });
    report.ensure(shape, "K7.not-yet-carries-only-the-need-key");
    report.ensure(waits.granted().is_none(), "K2.not-yet-opens-nothing");
    let id = entry_id(2);
    let got = attempt(report, "K2.lease-without-consent", async {
        let access = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        let stamp = sender_stamp(Sender::Person, now());
        access.lease(&id, &purpose(), &stamp).await.map(|_| ())
    });
    report.ensure(
        refused(got, VaultReason::NotYet),
        "K7.access-answers-code-not-yet-only",
    );
}

fn k3_kinds(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stamp = sender_stamp(Sender::Person, now());
    let (e1, e3) = (entry_id(1), entry_id(3));
    for (name, spec) in [("field", PLAIN), ("manager", MANAGER)] {
        let rule = format!("K3.{name}-cannot-lease");
        let got = attempt(report, &rule, async {
            let access = env.access(spec.0, spec.1, spec.2).await?;
            access.lease(&e1, &purpose(), &stamp).await.map(|_| ())
        });
        report.ensure(refused(got, VaultReason::NoAccess), &rule);
    }
    let rule = "K3.runner-cannot-use-person-work";
    let got = attempt(report, rule, async {
        let access = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        let results = [
            access.show_once(&e1, &stamp).await.map(|_| ()),
            access.input(&new_entry(), &stamp).await.map(|_| ()),
            access.list(&stamp).await.map(|_| ()),
            access.meta(&e1, &stamp).await.map(|_| ()),
        ];
        Ok::<_, crate::vault::VaultDenied>(
            results
                .iter()
                .all(|r| matches!(r, Err(d) if d.reason() == VaultReason::NoAccess)),
        )
    });
    report.ensure(matches!(got, Some(Ok(true))), rule);
    let rule = "K3.runner-needs-the-catalog-runs-with";
    let got = attempt(report, rule, async {
        let access = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        access.lease(&e3, &purpose(), &stamp).await.map(|_| ())
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
    let rule = "K3.runner-leases-what-it-runs-with (positive)";
    let got = attempt(report, rule, async {
        let access = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        access.lease(&e1, &purpose(), &stamp).await.map(|_| ())
    });
    report.ensure(matches!(got, Some(Ok(()))), rule);
}

fn k6_k7_consent(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stamp = sender_stamp(Sender::Person, now());
    let (e2, name) = (
        entry_id(2),
        AccessName::parse("runner:fs-module-broadcast").expect("a name"),
    );
    for (rule, spec) in [
        ("K6.runner-cannot-write-consent", BROADCAST),
        ("K6.plain-field-cannot-write-consent", PLAIN),
    ] {
        let got = attempt(report, rule, async {
            let access = env.access(spec.0, spec.1, spec.2).await?;
            access.allow(&e2, &name, &stamp).await
        });
        report.ensure(refused(got, VaultReason::NoAccess), rule);
    }
    let rule = "K6.management-field-writes-consent-and-the-runner-then-leases (positive)";
    let got = attempt(report, rule, async {
        let manager = env.access(MANAGER.0, MANAGER.1, MANAGER.2).await?;
        manager.allow(&e2, &name, &stamp).await?;
        let access = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        access.lease(&e2, &purpose(), &stamp).await.map(|_| ())
    });
    report.ensure(matches!(got, Some(Ok(()))), rule);
}

fn k12_connection(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stamp = sender_stamp(Sender::Person, now());
    let kinds = AccessKinds::standard(VaultSettings::standard());
    let make = |spec: (&str, &str, &str)| kinds.parse_spec(spec.0, spec.1, spec.2).expect("a spec");
    let rule = "K12.second-introduce-refused";
    let got = attempt(report, rule, async {
        let root = &env.open.root;
        let first = root.introduce(make(BROADCAST)).await;
        let second = root.introduce(make(BROADCAST)).await;
        (first.is_ok(), second.err().map(|d| d.reason()))
    });
    report.ensure(got == Some((true, Some(VaultReason::NoAccess))), rule);
    report.ensure(
        kinds
            .parse_spec("hacker", "fs-module-broadcast", "")
            .is_err(),
        "K12.unknown-kind-refused",
    );
    for (rule, spec) in [
        (
            "K12.unknown-module-refused",
            ("runner", "fs-module-nowhere", ""),
        ),
        (
            "K12.unknown-field-refused",
            ("person-field", "fs-broadcast", "no-such-field"),
        ),
        (
            "K12.runner-with-a-part-refused",
            ("runner", "fs-module-broadcast", "x"),
        ),
    ] {
        let got = attempt(report, rule, async {
            env.access(spec.0, spec.1, spec.2).await.map(|_| ())
        });
        report.ensure(matches!(got, Some(Err(_))), rule);
    }
    let rule = "K12.after-lock-a-held-access-is-locked";
    let held = attempt(report, rule, async {
        env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await
    });
    let Some(Ok(access)) = held else {
        report.fail(rule, Some("no access to hold"));
        return;
    };
    let lease =
        attempt(report, rule, access.lease(&entry_id(1), &purpose(), &stamp)).and_then(Result::ok);
    env.open.root.lock();
    let after = attempt(report, rule, access.lease(&entry_id(1), &purpose(), &stamp));
    report.ensure(
        refused(after.map(|r| r.map(|_| ())), VaultReason::Locked),
        rule,
    );
    if let Some(lease) = lease {
        let late = attempt(report, rule, lease.material());
        report.ensure(
            refused(late.map(|r| r.map(|_| ())), VaultReason::Locked),
            "K12.after-lock-a-lease-is-locked",
        );
    }
}
