//! Rows of the facts port.
//!
//! Pattern: Template Method.

use std::collections::BTreeSet;

use super::{Fault, Rows};
use crate::ActorFacts;

/// Rows of [`ActorFacts`]: `stable` (reading changes nothing), `one-per-track`.
#[must_use]
pub fn check_facts(facts: &dyn ActorFacts) -> Vec<Fault> {
    let mut rows = Rows::default();
    rows.check(
        facts.kind() == facts.kind()
            && facts.states() == facts.states()
            && facts.member_count() == facts.member_count(),
        "stable",
        facts.kind(),
    );
    let mut tracks = BTreeSet::new();
    for held in facts.states() {
        rows.check(tracks.insert(held.track()), "one-per-track", held.track());
    }
    rows.0
}
