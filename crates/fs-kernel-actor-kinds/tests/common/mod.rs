//! Shared sample objects of the tests of a change of kind. The kinds here are samples, not the kinds of any package.

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_kernel_actor_kinds::{
    Ability, AbilityKey, ActorFacts, ActorKindKey, Binding, Consequence, HomeKey, KindDirectory,
    KindGraph, KindRule, KindRuling, MemberCount, Missing, ResolvedKind, StateHeld, Step, TextKey,
    TrackKey, Warnings,
};
use fs_kernel_decision::{ReasonCode, Reasons, Ruling};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::{CheckedName, CommandKey};

pub fn kind(text: &str) -> ActorKindKey {
    ActorKindKey::parse(text).expect("sample key")
}

pub fn ability(text: &str) -> AbilityKey {
    AbilityKey::parse(text).expect("sample key")
}

pub struct Sample(AbilityKey, Binding);

impl Keyed for Sample {
    fn key(&self) -> &str {
        self.0.as_str()
    }
}

impl Ability for Sample {
    fn ability_key(&self) -> &AbilityKey {
        &self.0
    }

    fn label(&self) -> TextKey {
        TextKey::parse("sample.ability").expect("sample key")
    }

    fn binding(&self) -> Binding {
        self.1
    }
}

pub struct Rule(CommandKey, KindRuling);

impl KindRule for Rule {
    fn command(&self) -> &CommandKey {
        &self.0
    }

    fn check(&self, _: &dyn ActorFacts, _: &Step) -> KindRuling {
        self.1.clone()
    }
}

pub fn rule(step: &Step, says: KindRuling) -> Arc<dyn KindRule> {
    Arc::new(Rule(step.command().clone(), says))
}

pub fn warn(text: &str) -> KindRuling {
    let consequence = Consequence::named(TextKey::parse(text).expect("sample key"));
    Ruling::Yes(Warnings::default().and(consequence))
}

pub fn no(code: &'static str) -> KindRuling {
    Ruling::No(Reasons::one(Missing::named(ReasonCode::fixed(code))))
}

pub struct Directory {
    kinds: BTreeMap<ActorKindKey, ResolvedKind>,
    abilities: Vec<Sample>,
}

impl KindDirectory for Directory {
    fn resolve(&self, asked: &ActorKindKey) -> Option<&ResolvedKind> {
        self.kinds.get(asked)
    }

    fn ability(&self, asked: &AbilityKey) -> Option<&dyn Ability> {
        self.abilities
            .iter()
            .find(|known| &known.0 == asked)
            .map(|known| known as &dyn Ability)
    }

    fn graph(&self) -> KindGraph {
        KindGraph {
            nodes: self.kinds.keys().cloned().collect(),
            edges: Vec::new(),
        }
    }
}

pub fn directory() -> Directory {
    let leave = Step::leaving(kind("xx.old"));
    let enter = Step::entering(kind("xx.new"));
    let of = |key: &str, home: HomeKey| {
        ResolvedKind::of(kind(key))
            .descending_from([ActorKindKey::top()])
            .at_home(home)
    };
    let track = TrackKey::parse("registration").expect("sample key");
    let kinds = [
        ResolvedKind::of(ActorKindKey::top()),
        of("core.ai", HomeKey::person()).granting([ability("is-ai")]),
        of("core.human", HomeKey::person()).granting([ability("is-human"), ability("can-sign")]),
        of("core.group", HomeKey::group()),
        of("xx.old", HomeKey::person())
            .on_tracks([track])
            .ruled_by([rule(&leave, warn("warn.leave"))]),
        of("xx.new", HomeKey::person())
            .granting([ability("can-sign")])
            .ruled_by([rule(&enter, warn("warn.enter"))]),
        of("xx.strict", HomeKey::group())
            .granting([ability("is-human"), ability("nobody-knows")])
            .ruled_by([rule(&enter, no("lack.one")), rule(&enter, no("lack.two"))]),
        of("xx.quiet", HomeKey::person()).ruled_by([rule(&enter, Ruling::Nothing)]),
        of("xx.typo", HomeKey::person()).never_having([ability("can-sgin")]),
    ];
    Directory {
        kinds: kinds.into_iter().map(|k| (k.key().clone(), k)).collect(),
        abilities: vec![
            Sample(ability("is-ai"), Binding::Fixed),
            Sample(ability("is-human"), Binding::Fixed),
            Sample(ability("can-sign"), Binding::Changeable),
        ],
    }
}

pub struct Actor(pub ActorKindKey, pub Vec<StateHeld>);

impl ActorFacts for Actor {
    fn kind(&self) -> &ActorKindKey {
        &self.0
    }

    fn states(&self) -> &[StateHeld] {
        &self.1
    }

    fn member_count(&self) -> Option<MemberCount> {
        None
    }
}

pub fn actor(of: &str) -> Actor {
    Actor(kind(of), Vec::new())
}
