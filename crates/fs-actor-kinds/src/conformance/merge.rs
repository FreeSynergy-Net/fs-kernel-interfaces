//! Rows of the merge of rulings.
//!
//! Pattern: Template Method.

use super::{Fault, Rows};
use crate::{ActorFacts, KindRuling, ResolvedKind, Step};

/// Rows of [`ResolvedKind::try_step`] against the single rules of the kind: `merge-no` (the whole is a no exactly when
/// one rule says no), `merge-collects` (a no keeps all that every refusing rule lacks; a yes keeps every warning).
#[must_use]
pub fn check_try_step(kind: &ResolvedKind, actor: &dyn ActorFacts, step: &Step) -> Vec<Fault> {
    let mut rows = Rows::default();
    let whole = kind.try_step(actor, step);
    let single: Vec<KindRuling> = kind
        .rules_for(step.command())
        .map(|rule| rule.check(actor, step))
        .collect();
    let refused = single.iter().any(|one| matches!(one, KindRuling::No(_)));
    rows.check(
        matches!(whole, KindRuling::No(_)) == refused,
        "merge-no",
        kind.key(),
    );
    for one in &single {
        let kept = match (&whole, one) {
            (KindRuling::No(all), KindRuling::No(own)) => {
                own.iter().all(|m| all.iter().any(|a| a == m))
            }
            (KindRuling::Yes(all), KindRuling::Yes(own)) => {
                own.iter().all(|c| all.iter().any(|a| a == c))
            }
            (KindRuling::No(_), KindRuling::Yes(_)) => true,
            (KindRuling::Yes(_), KindRuling::No(_)) => false,
        };
        rows.check(kept, "merge-collects", kind.key());
    }
    rows.0
}
