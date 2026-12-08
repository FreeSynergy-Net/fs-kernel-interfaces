//! Rows of the merge of rulings.
//!
//! Pattern: Template Method.

use fs_kernel_decision::Ruling;

use super::{Fault, Rows};
use crate::{ActorFacts, KindRuling, ResolvedKind, Step};

/// Rows of [`ResolvedKind::try_step`] against the single rules of the kind: `merge-no` (the whole is a no exactly when
/// one rule says no), `merge-yes` (the whole is a yes only when every rule says yes: silence and waiting are none),
/// `merge-collects` (a no keeps all that every refusing rule lacks; a yes keeps every warning).
#[must_use]
pub fn check_try_step(kind: &ResolvedKind, actor: &dyn ActorFacts, step: &Step) -> Vec<Fault> {
    let mut rows = Rows::default();
    let whole = kind.try_step(actor, step);
    let single: Vec<KindRuling> = kind
        .rules_for(step.command())
        .map(|rule| rule.check(actor, step))
        .collect();
    let refused = single.iter().any(|one| matches!(one, Ruling::No(_)));
    rows.check(
        matches!(whole, Ruling::No(_)) == refused,
        "merge-no",
        kind.key(),
    );
    rows.check(
        matches!(whole, Ruling::Yes(_)) == single.iter().all(|one| matches!(one, Ruling::Yes(_))),
        "merge-yes",
        kind.key(),
    );
    for one in &single {
        let kept = match (&whole, one) {
            (Ruling::No(all), Ruling::No(own)) => own.iter().all(|m| all.iter().any(|a| a == m)),
            (Ruling::Yes(all), Ruling::Yes(own)) => own.iter().all(|c| all.iter().any(|a| a == c)),
            (_, Ruling::No(_)) => false,
            _ => true,
        };
        rows.check(kept, "merge-collects", kind.key());
    }
    rows.0
}
