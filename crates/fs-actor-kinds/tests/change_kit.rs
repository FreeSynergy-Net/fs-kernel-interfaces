//! The kit of a change of kind against sample directories, good and lax.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use common::{Directory, ability, actor, directory, kind};
use fs_actor_kinds::conformance::{check_change, check_directory};
use fs_actor_kinds::{Ability, AbilityKey, ActorKindKey, KindDirectory, KindGraph, ResolvedKind};

#[test]
fn the_kit_passes_the_sample_directory() {
    let directory = directory();
    let from = ["core.ai", "core.human", "core.actor", "xx.old", "yy.gone"];
    let to = [
        "core.human",
        "core.group",
        "xx.new",
        "xx.strict",
        "xx.quiet",
        "yy.never",
    ];
    for from in from {
        for to in to {
            assert_eq!(
                check_change(&directory, &actor(from), &kind(to)),
                [],
                "{from} -> {to}"
            );
        }
    }
}

/// A directory that tells the change another story than it tells afterwards: the first two kinds asked for are two
/// that may change into each other. No directory can replace the change itself, so this is how a yes goes wrong.
struct Fickle(Directory, AtomicUsize);

impl KindDirectory for Fickle {
    fn resolve(&self, asked: &ActorKindKey) -> Option<&ResolvedKind> {
        match self.1.fetch_add(1, Ordering::SeqCst) {
            0 => self.0.resolve(&kind("xx.old")),
            1 => self.0.resolve(&kind("xx.new")),
            _ => self.0.resolve(asked),
        }
    }

    fn ability(&self, asked: &AbilityKey) -> Option<&dyn Ability> {
        self.0.ability(asked)
    }

    fn graph(&self) -> KindGraph {
        self.0.graph()
    }
}

#[test]
fn the_kit_catches_a_change_that_lets_through() {
    let broken = |from: &str, to: &str| -> Vec<&'static str> {
        let fickle = Fickle(directory(), AtomicUsize::new(0));
        let faults = check_change(&fickle, &actor(from), &kind(to));
        faults.iter().map(|f| f.rule).collect()
    };
    assert_eq!(
        broken("core.ai", "core.human"),
        ["fixed-kept", "fixed-kept", "change-yes"]
    );
    assert_eq!(
        broken("xx.old", "core.group"),
        ["change-home", "change-yes"]
    );
    assert_eq!(
        broken("yy.gone", "xx.new"),
        ["change-unknown", "change-yes"]
    );
    let strict = broken("xx.old", "xx.strict");
    assert!(strict.contains(&"change-collects"), "{strict:?}");
}

#[test]
fn the_kit_wants_every_granted_ability_known() {
    let directory = directory();
    let faults = check_directory(
        &directory,
        &[kind("xx.strict")],
        &kind("yy.gone"),
        &ability("can-sign"),
    );
    let rules: Vec<&str> = faults.iter().map(|f| f.rule).collect();
    assert_eq!(rules, ["ability-known"]);
}
