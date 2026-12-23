//! Rows K1, K8, K9, K10: the null access, the canary, the one-use lease, the closed refusals.
//!
//! Pattern: Template Method (rows over a fresh vault each).

use fs_kernel_decision::{Ruling, Why};
use fs_kernel_types::CheckedName;

use super::fake::entry_id;
use super::fixture::{Report, VaultFixture};
use super::run::{Env, attempt, now};
use super::world::{Sender, canary_value, sender_stamp};
use crate::vault::{
    AccessKinds, AccessName, EntryFacts, EntryKind, EntryLabel, Granted, NewEntry, NoVaultAccess,
    Purpose, VaultAccess, VaultAction, VaultAsk, VaultDenied, VaultReason, VaultSettings,
};
use crate::vault_capnp::EntryState;

const BROADCAST: (&str, &str, &str) = ("runner", "fs-module-broadcast", "");
const MANAGER: (&str, &str, &str) = ("person-field", "fs-vaults", "vault-list");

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
    k1_null_access(report);
    k8_k9_canary_and_life(fixture, report);
    k10_closed_codes(fixture, report);
}

/// The result of every method of `access`, values dropped.
async fn every_method(access: &dyn VaultAccess) -> Vec<Result<(), VaultDenied>> {
    let stamp = sender_stamp(Sender::Person, now());
    let (id, name) = (
        entry_id(1),
        AccessName::parse("runner:fs-module-broadcast").expect("a name"),
    );
    vec![
        access.lease(&id, &purpose(), &stamp).await.map(|_| ()),
        access.show_once(&id, &stamp).await.map(|_| ()),
        access.input(&new_entry(), &stamp).await.map(|_| ()),
        access.generate(&new_entry(), 8, &stamp).await.map(|_| ()),
        access.rotate(&id, &stamp).await.map(|_| ()),
        access.confirm(&id, &stamp).await,
        access.cancel_rotate(&id, &stamp).await,
        access.disable(&id, &stamp).await,
        access.enable(&id, &stamp).await,
        access.forget(&id, &stamp).await,
        access.meta(&id, &stamp).await.map(|_| ()),
        access.list(&stamp).await.map(|_| ()),
        access.allow(&id, &name, &stamp).await,
        access.change_way(&stamp).await,
        access.claim_input(&id, &stamp).await,
    ]
}

fn k1_null_access(report: &mut Report) {
    let rule = "K1.no-vault-access-answers-no-access-everywhere";
    let got = attempt(report, rule, every_method(&NoVaultAccess));
    let ok = got.is_some_and(|all| {
        all.len() == VaultAction::ALL.len()
            && all
                .iter()
                .all(|r| matches!(r, Err(d) if *d == VaultDenied::no_access()))
    });
    report.ensure(ok, rule);
}

fn k8_k9_canary_and_life(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let canary = canary_value();
    let stamp = sender_stamp(Sender::Person, now());
    let kinds = AccessKinds::standard(VaultSettings::standard());
    let access_kind = kinds
        .parse_spec(BROADCAST.0, BROADCAST.1, BROADCAST.2)
        .expect("a spec");
    let facts = EntryFacts {
        kind: EntryKind::parse("stream-key").expect("a kind"),
        state: EntryState::Active,
        allowed: Vec::new(),
    };
    let ask = VaultAsk::new(VaultAction::Lease, &facts, &access_kind);
    let ruling: Ruling<Granted, VaultDenied> = Ruling::Yes(Granted::by_rules());
    let no: Ruling<Granted, VaultDenied> = Ruling::No(VaultDenied::because(VaultReason::NoAccess));
    let rule = "K8.debug-holds-no-canary";
    let got = attempt(report, rule, async {
        let manager = env.access(MANAGER.0, MANAGER.1, MANAGER.2).await?;
        let listed = manager.list(&stamp).await?;
        let runner = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        let lease = runner.lease(&entry_id(1), &purpose(), &stamp).await?;
        let mut shown = vec![
            format!("{ask:?}"),
            format!("{ruling:?}"),
            format!("{no:?}"),
            format!("{access_kind:?}"),
            format!("{lease:?}"),
            format!("{listed:?}"),
        ];
        let value = lease.material().await?;
        shown.push(format!("{value:?}"));
        let positive = value.expose_secret() == &canary;
        Ok::<_, VaultDenied>((positive, shown))
    });
    match got {
        Some(Ok((positive, shown))) => {
            let clean = shown
                .iter()
                .all(|s| !s.contains("CANARY") && !s.contains("5d1f9c2e"));
            report.ensure(clean, rule);
            report.ensure(
                positive,
                "K8.the-value-comes-out-by-material-only (positive)",
            );
        }
        _ => report.fail(rule, Some("no answer to examine")),
    }
    let rule = "K9.a-lease-ends-with-its-life";
    let got = attempt(report, rule, async {
        let runner = env.access(BROADCAST.0, BROADCAST.1, BROADCAST.2).await?;
        let lease = runner.lease(&entry_id(1), &purpose(), &stamp).await?;
        (env.open.end_lease_life)();
        lease.material().await.map(|_| ())
    });
    report.ensure(super::run::refused(got, VaultReason::LeaseUsed), rule);
}

fn k10_closed_codes(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let allowed: Vec<&str> = VaultReason::ALL.iter().map(|r| r.word()).collect();
    let rule = "K10.every-refusal-is-from-the-closed-set";
    let got = attempt(report, rule, async {
        let mut all = Vec::new();
        for spec in [BROADCAST, MANAGER] {
            let access = env.access(spec.0, spec.1, spec.2).await?;
            all.extend(every_method(access.as_ref()).await);
        }
        all.extend(every_method(&NoVaultAccess).await);
        Ok::<_, VaultDenied>(all)
    });
    let ok = got.is_some_and(|r| {
        r.is_ok_and(|all| {
            all.iter().filter_map(|r| r.as_ref().err()).all(|d| {
                let code = d.code();
                let text = format!("{d:?}");
                allowed.contains(&code.as_str())
                    && !text.contains("stream-key")
                    && !text.contains("01010101")
            })
        })
    });
    report.ensure(ok, rule);
}
