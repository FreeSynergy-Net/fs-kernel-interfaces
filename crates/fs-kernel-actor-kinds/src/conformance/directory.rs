//! Rows of a directory.
//!
//! Pattern: Template Method.

use std::collections::BTreeSet;

use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CheckedName;

use super::{Fault, Rows};
use crate::{AbilityKey, ActorFilter, ActorKindKey, KindDirectory, KindRulings};

/// Rows of a [`KindDirectory`] over `known` kinds, one `unknown` kind and one `ability`: `unknown` (no kind, and every
/// question about it is `Open`), `known` (resolves under its own key), `graph-node`, `ancestor-known`, `edge-ends`,
/// `edge-ancestor` (a parent is among the ancestors of the child), `ancestor-once`, `top-is-ancestor` and `home-known`
/// (both for every kind but the top) and `ability-known` (every ability a kind grants or never has is known,
/// under its own key).
#[must_use]
pub fn check_directory(
    directory: &dyn KindDirectory,
    known: &[ActorKindKey],
    unknown: &ActorKindKey,
    ability: &AbilityKey,
) -> Vec<Fault> {
    let mut rows = Rows::default();
    rows.check(
        directory.resolve(unknown).is_none()
            && directory.has(unknown, ability) == Answer::Open
            && directory.matches(unknown, &ActorFilter::default()) == Answer::Open,
        "unknown",
        unknown,
    );
    let graph = directory.graph();
    for key in known {
        rows.check(graph.nodes.contains(key), "graph-node", key);
        let Some(kind) = directory.resolve(key) else {
            rows.check(false, "known", key);
            continue;
        };
        rows.check(kind.key() == key, "known", key);
        if key != &ActorKindKey::top() {
            rows.check(
                kind.ancestors().contains(&ActorKindKey::top()),
                "top-is-ancestor",
                key,
            );
            rows.check(kind.home().is_some(), "home-known", key);
        }
        for named in kind.granted().chain(kind.never()) {
            rows.check(
                directory
                    .ability(named)
                    .is_some_and(|a| a.ability_key() == named && a.key() == named.as_str()),
                "ability-known",
                named,
            );
        }
        let mut seen = BTreeSet::new();
        for ancestor in kind.ancestors() {
            rows.check(seen.insert(ancestor), "ancestor-once", ancestor);
            rows.check(
                directory.resolve(ancestor).is_some(),
                "ancestor-known",
                ancestor,
            );
        }
    }
    for edge in &graph.edges {
        rows.check(
            graph.nodes.contains(&edge.child) && graph.nodes.contains(&edge.parent),
            "edge-ends",
            &edge.child,
        );
        rows.check(
            directory
                .resolve(&edge.child)
                .is_some_and(|child| child.ancestors().contains(&edge.parent)),
            "edge-ancestor",
            &edge.child,
        );
    }
    rows.0
}
