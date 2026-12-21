//! Rows K14: a secret a dialog types FOR a module (pending, claim, cancel).
//!
//! Pattern: Template Method (rows over a fresh vault each).

use fs_types::{CheckedName, Secret, SecretId};

use super::fixture::{Report, VaultFixture};
use super::run::{Env, attempt, now, refused};
use super::world::{Sender, sender_stamp};
use crate::vault::{
    AccessName, EntryKind, EntryLabel, InputTarget, NewEntry, PendingInput, Purpose, VaultDenied,
    VaultReason,
};

const FIELD: (&str, &str, &str) = ("person-field", "fs-broadcast", "stream-key");
const TARGET: (&str, &str, &str) = ("runner", "fs-module-broadcast", "");
const OTHER: (&str, &str, &str) = ("runner", "fs-module-other", "");

fn typed_for_broadcast() -> NewEntry {
    let target = InputTarget::new(
        AccessName::parse("runner:fs-module-broadcast").expect("a name"),
        fs_types::contract_name::CommandKey::parse("broadcast.start").expect("a command key"),
    );
    NewEntry::new(
        EntryKind::parse("stream-key").expect("a kind"),
        EntryLabel::parse("typed in a dialog").expect("a label"),
    )
    .bound_to(target)
}

fn purpose() -> Purpose {
    Purpose::parse("deploy.broadcast-start").expect("a purpose")
}

/// The dialog types a value for the broadcast module: the id and the cancel capability.
async fn typed(env: &Env<'_>) -> Result<(SecretId, PendingInput), VaultDenied> {
    let stamp = sender_stamp(Sender::Person, now());
    let field = env.access(FIELD.0, FIELD.1, FIELD.2).await?;
    let field = field.input(&typed_for_broadcast(), &stamp).await?;
    field.submit_pending(Secret::new(b"typed".to_vec())).await
}

pub(super) fn run(fixture: &dyn VaultFixture, report: &mut Report) {
    k14_claim(fixture, report);
    k14_cancel(fixture, report);
}

fn k14_claim(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stamp = sender_stamp(Sender::Person, now());
    // Pending: nobody can use it, not even the target door, until it is claimed.
    let rule = "K14.a-pending-entry-cannot-be-leased";
    let got = attempt(report, rule, async {
        let (id, _keep) = typed(&env).await?;
        let door = env.access(TARGET.0, TARGET.1, TARGET.2).await?;
        door.lease(&id, &purpose(), &stamp).await.map(|_| ())
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
    // Another door cannot claim it; the answer is that of an unknown id.
    let rule = "K14.a-door-other-than-the-target-cannot-claim";
    let got = attempt(report, rule, async {
        let (id, _keep) = typed(&env).await?;
        let other = env.access(OTHER.0, OTHER.1, OTHER.2).await?;
        other.claim_input(&id, &stamp).await
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
    // The field that typed it cannot claim it either.
    let rule = "K14.the-typing-field-cannot-claim";
    let got = attempt(report, rule, async {
        let (id, _keep) = typed(&env).await?;
        let field = env.access(FIELD.0, FIELD.1, FIELD.2).await?;
        field.claim_input(&id, &stamp).await
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
    // The target door claims once; then it can use it; a second claim is refused.
    let rule = "K14.the-target-door-claims-once-and-then-leases";
    let got = attempt(report, rule, async {
        let (id, _keep) = typed(&env).await?;
        let door = env.access(TARGET.0, TARGET.1, TARGET.2).await?;
        door.claim_input(&id, &stamp).await?;
        door.lease(&id, &purpose(), &stamp).await?;
        Ok::<_, VaultDenied>(door.claim_input(&id, &stamp).await)
    });
    report.ensure(
        matches!(got, Some(Ok(Err(ref d))) if d.reason() == VaultReason::NoAccess),
        rule,
    );
    // An id nobody typed answers the same as a refusal: no way to tell them apart.
    let rule = "K14.an-unknown-id-and-a-foreign-id-answer-alike";
    let got = attempt(report, rule, async {
        let door = env.access(TARGET.0, TARGET.1, TARGET.2).await?;
        Ok::<_, VaultDenied>(
            door.claim_input(&super::fake::entry_id(77), &stamp)
                .await
                .err()
                .map(|d| d.reason()),
        )
    });
    report.ensure(matches!(got, Some(Ok(Some(VaultReason::NoAccess)))), rule);
}

fn k14_cancel(fixture: &dyn VaultFixture, report: &mut Report) {
    let env = Env::new(fixture);
    let stamp = sender_stamp(Sender::Person, now());
    // Cancelling a pending entry works once; the entry is then gone for the target door.
    let rule = "K14.cancel-wipes-a-pending-entry";
    let got = attempt(report, rule, async {
        let (id, keep) = typed(&env).await?;
        keep.cancel().await?;
        let door = env.access(TARGET.0, TARGET.1, TARGET.2).await?;
        Ok::<_, VaultDenied>(door.claim_input(&id, &stamp).await)
    });
    report.ensure(
        matches!(got, Some(Ok(Err(ref d))) if d.reason() == VaultReason::NoAccess),
        rule,
    );
    // Cancel after the claim is refused: it would take away what the module already holds.
    let rule = "K14.cancel-after-the-claim-is-refused";
    let got = attempt(report, rule, async {
        let (id, keep) = typed(&env).await?;
        let door = env.access(TARGET.0, TARGET.1, TARGET.2).await?;
        door.claim_input(&id, &stamp).await?;
        keep.cancel().await
    });
    report.ensure(refused(got, VaultReason::NoAccess), rule);
}
