//! Rows of the registry entries and of a rule.
//!
//! Pattern: Template Method.

use std::collections::BTreeSet;

use fs_kernel_types::contract_name::CheckedName;

use super::{Fault, Rows};
use crate::{Ability, ActorFacts, ActorKind, ActorKindKey, KindRule, Step};

/// Rows of an [`ActorKind`]: `keyed` (registry key and kind key are one), `stable`, `root` (only the top kind has no
/// parent), `self` (no kind extends itself), `parent-twice`, `ability-twice` (also granted and never at once),
/// `track-twice`.
#[must_use]
pub fn check_kind(kind: &dyn ActorKind) -> Vec<Fault> {
    let mut rows = Rows::default();
    let key = kind.kind_key();
    rows.check(kind.key() == key.as_str(), "keyed", key);
    rows.check(
        kind.extends() == kind.extends()
            && kind.abilities() == kind.abilities()
            && kind.tracks() == kind.tracks()
            && kind.home() == kind.home()
            && kind.as2_type() == kind.as2_type()
            && kind.label() == kind.label(),
        "stable",
        key,
    );
    rows.check(
        kind.extends().is_empty() == (key == &ActorKindKey::top()),
        "root",
        key,
    );
    rows.check(!kind.extends().contains(key), "self", key);
    let mut parents = BTreeSet::new();
    for parent in kind.extends() {
        rows.check(parents.insert(parent), "parent-twice", parent);
    }
    let mut abilities = BTreeSet::new();
    for line in kind.abilities() {
        rows.check(
            abilities.insert(line.ability()),
            "ability-twice",
            line.ability(),
        );
    }
    let mut tracks = BTreeSet::new();
    for track in kind.tracks() {
        rows.check(tracks.insert(track), "track-twice", track);
    }
    rows.0
}

/// Rows of an [`Ability`]: `keyed`, `stable`.
#[must_use]
pub fn check_ability(ability: &dyn Ability) -> Vec<Fault> {
    let mut rows = Rows::default();
    let key = ability.ability_key();
    rows.check(ability.key() == key.as_str(), "keyed", key);
    rows.check(
        ability.binding() == ability.binding() && ability.label() == ability.label(),
        "stable",
        key,
    );
    rows.0
}

/// Rows of a [`KindRule`] over the steps the fixture gives: `command-stable`, `other-command` (the fixture's steps are
/// the rule's own), `deterministic`.
#[must_use]
pub fn check_rule(rule: &dyn KindRule, asked: &[(&dyn ActorFacts, Step)]) -> Vec<Fault> {
    let mut rows = Rows::default();
    let command = rule.command();
    rows.check(command == rule.command(), "command-stable", command);
    for (actor, step) in asked {
        rows.check(step.command() == command, "other-command", step.command());
        rows.check(
            rule.check(*actor, step) == rule.check(*actor, step),
            "deterministic",
            command,
        );
    }
    rows.0
}
