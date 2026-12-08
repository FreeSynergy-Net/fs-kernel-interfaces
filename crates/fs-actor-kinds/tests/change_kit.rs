//! The kit of a change of kind against sample directories, good and lax.

mod common;

use common::{Directory, ability, actor, directory, kind};
use fs_actor_kinds::conformance::{check_change, check_directory};
use fs_actor_kinds::{
    Ability, AbilityKey, ActorFacts, ActorKindKey, KindChange, KindDirectory, KindGraph, Lacking,
    ResolvedKind,
};
use fs_kernel_decision::Ruling;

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

/// A directory that overrides the change and lets everything through.
struct Lax(Directory, Directory);

impl KindDirectory for Lax {
    fn resolve(&self, asked: &ActorKindKey) -> Option<&ResolvedKind> {
        self.0.resolve(asked)
    }

    fn ability(&self, asked: &AbilityKey) -> Option<&dyn Ability> {
        self.0.ability(asked)
    }

    fn graph(&self) -> KindGraph {
        self.0.graph()
    }

    fn change(&self, _: &dyn ActorFacts, _: &ActorKindKey) -> Ruling<KindChange, Lacking> {
        self.1.change(&actor("xx.old"), &kind("xx.new"))
    }
}

#[test]
fn the_kit_catches_a_directory_that_lets_through() {
    let lax = Lax(directory(), directory());
    let broken = |from: &str, to: &str| -> Vec<&'static str> {
        let faults = check_change(&lax, &actor(from), &kind(to));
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
