//! The kit of a change of kind against sample directories, good and lax.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use common::{Directory, ability, actor, directory, kind};
use fs_kernel_actor_kinds::conformance::{check_change, check_directory};
use fs_kernel_actor_kinds::{
    Ability, AbilityKey, ActorFilter, ActorKindKey, HomeKey, KindDirectory, KindGraph, KindRulings,
    Missing, ResolvedKind,
};
use fs_kernel_decision::{Answer, Ruling};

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

/// A directory that tells the change another story than it tells afterwards: the first two answers are kinds under the
/// asked keys that may change into each other. No directory can replace the change itself, so this is how a yes goes
/// wrong.
struct Fickle(Directory, AtomicUsize, [ResolvedKind; 2]);

impl Fickle {
    fn between(from: &str, to: &str) -> Self {
        let harmless = |key: &str| ResolvedKind::of(kind(key)).at_home(HomeKey::person());
        let first = [harmless(from), harmless(to).granting([ability("can-sign")])];
        Self(directory(), AtomicUsize::new(0), first)
    }
}

impl KindDirectory for Fickle {
    fn resolve(&self, asked: &ActorKindKey) -> Option<&ResolvedKind> {
        let nth = self.1.fetch_add(1, Ordering::SeqCst);
        self.2.get(nth).or_else(|| self.0.resolve(asked))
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
        let fickle = Fickle::between(from, to);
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

/// A directory that answers every question with the same kind, whatever was asked.
struct Misnamed(Directory);

impl KindDirectory for Misnamed {
    fn resolve(&self, _: &ActorKindKey) -> Option<&ResolvedKind> {
        self.0.resolve(&kind("core.human"))
    }

    fn ability(&self, asked: &AbilityKey) -> Option<&dyn Ability> {
        self.0.ability(asked)
    }

    fn graph(&self) -> KindGraph {
        self.0.graph()
    }
}

#[test]
fn a_kind_handed_back_under_another_key_is_unknown() {
    let misnamed = Misnamed(directory());
    let ai = kind("core.ai");
    assert_eq!(misnamed.has(&ai, &ability("can-sign")), Answer::Open);
    assert_eq!(misnamed.matches(&ai, &ActorFilter::default()), Answer::Open);
    let Ruling::No(lacking) = misnamed.change(&actor("core.ai"), &kind("xx.new")) else {
        panic!("a misnamed kind must refuse the change");
    };
    let unknown: Vec<_> = lacking.iter().filter_map(Missing::kind).collect();
    assert_eq!(unknown, [&ai, &kind("xx.new")]);
}

#[test]
fn the_kit_wants_every_never_ability_known() {
    let faults = check_directory(
        &directory(),
        &[kind("xx.typo")],
        &kind("yy.gone"),
        &ability("can-sign"),
    );
    let rules: Vec<&str> = faults.iter().map(|f| f.rule).collect();
    assert_eq!(rules, ["ability-known"]);
}
