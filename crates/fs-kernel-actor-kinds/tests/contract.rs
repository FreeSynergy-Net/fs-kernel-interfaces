//! The kit against the smallest sample objects, and the form of the keys. No real kind is defined here.

use std::sync::Arc;

use fs_kernel_actor_kinds::conformance::{
    check_consent, check_directory, check_facts, check_home_keys, check_kind, check_rule,
    check_try_step,
};
use fs_kernel_actor_kinds::{
    Ability, AbilityKey, ActorFacts, ActorKind, ActorKindKey, Consequence, KindDirectory,
    KindGraph, KindRule, KindRuling, MemberCount, Missing, ResolvedKind, StateHeld, Step, TextKey,
    Warnings,
};
use fs_kernel_decision::{ReasonCode, Reasons, Ruling};
use fs_kernel_registry::Keyed;
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, CommandKey};

fn kind(text: &str) -> ActorKindKey {
    ActorKindKey::parse(text).expect("sample key")
}

struct Top(ActorKindKey);

impl Keyed for Top {
    fn key(&self) -> &str {
        self.0.as_str()
    }
}

impl ActorKind for Top {
    fn kind_key(&self) -> &ActorKindKey {
        &self.0
    }

    fn extends(&self) -> &[ActorKindKey] {
        &[]
    }

    fn label(&self) -> TextKey {
        TextKey::parse("actor-kind.core.actor").expect("sample key")
    }
}

struct OnlyTop(ResolvedKind);

impl KindDirectory for OnlyTop {
    fn resolve(&self, asked: &ActorKindKey) -> Option<&ResolvedKind> {
        (asked == self.0.key()).then_some(&self.0)
    }

    fn ability(&self, _: &AbilityKey) -> Option<&dyn Ability> {
        None
    }

    fn graph(&self) -> KindGraph {
        KindGraph {
            nodes: vec![self.0.key().clone()],
            edges: Vec::new(),
        }
    }
}

#[test]
fn sample_objects_pass_the_kit() {
    let top = ActorKindKey::top();
    assert_eq!(top, kind("core.actor"));
    assert_eq!(check_kind(&Top(top.clone())), []);
    let directory = OnlyTop(ResolvedKind::of(top.clone()));
    let ability = AbilityKey::parse("can-sign").expect("sample key");
    assert_eq!(
        check_directory(&directory, &[top], &kind("xx.none"), &ability),
        []
    );
}

#[test]
fn an_actor_kind_key_is_package_and_name() {
    assert!(ActorKindKey::parse("de.verein").is_ok());
    assert!(ActorKindKey::parse("core.legal-person").is_ok());
    for bad in ["verein", "de.a.b", "de.", ".a", "De.a", "de.a-", "de.a--b"] {
        assert_eq!(
            ActorKindKey::parse(bad),
            Err(TypeProblem::Character),
            "{bad}"
        );
    }
    assert_eq!(ActorKindKey::parse(""), Err(TypeProblem::Empty));
}

#[test]
fn a_home_key_is_checked_and_the_kit_rows_hold() {
    assert_eq!(check_home_keys(), []);
}

#[test]
fn the_consent_proof_kit_rows_hold() {
    assert_eq!(check_consent(), []);
}

fn text(key: &str) -> TextKey {
    TextKey::parse(key).expect("sample key")
}

fn lack(code: &'static str) -> Reasons<Missing> {
    Reasons::one(Missing::named(ReasonCode::fixed(code)))
}

struct Someone(ActorKindKey);

impl ActorFacts for Someone {
    fn kind(&self) -> &ActorKindKey {
        &self.0
    }

    fn states(&self) -> &[StateHeld] {
        &[]
    }

    fn member_count(&self) -> Option<MemberCount> {
        None
    }
}

struct Says(CommandKey, KindRuling);

impl KindRule for Says {
    fn command(&self) -> &CommandKey {
        &self.0
    }

    fn check(&self, _: &dyn ActorFacts, _: &Step) -> KindRuling {
        self.1.clone()
    }
}

#[test]
fn every_rule_is_asked_and_nothing_is_lost() {
    let command = CommandKey::parse("actor.state.enter").expect("sample key");
    let warn = Ruling::Yes(Warnings::default().and(Consequence::named(text("warn.one"))));
    let no = |what: &'static str| -> KindRuling { Ruling::No(lack(what)) };
    let rule = |says: KindRuling| Arc::new(Says(command.clone(), says)) as Arc<dyn KindRule>;
    let actor = Someone(ActorKindKey::top());
    let step = Step::of(command.clone());
    let yes_only = ResolvedKind::of(ActorKindKey::top()).ruled_by([rule(warn.clone())]);
    let refusing = ResolvedKind::of(ActorKindKey::top()).ruled_by([
        rule(no("lack.one")),
        rule(warn.clone()),
        rule(no("lack.two")),
    ]);

    assert_eq!(yes_only.try_step(&actor, &step), warn);
    assert_eq!(
        refusing.try_step(&actor, &step),
        Ruling::No(lack("lack.one").join(lack("lack.two")))
    );
    assert_eq!(check_try_step(&yes_only, &actor, &step), []);
    assert_eq!(check_try_step(&refusing, &actor, &step), []);
    assert_eq!(check_facts(&actor), []);
    assert_eq!(
        check_rule(&Says(command.clone(), warn), &[(&actor, step)]),
        []
    );
}
