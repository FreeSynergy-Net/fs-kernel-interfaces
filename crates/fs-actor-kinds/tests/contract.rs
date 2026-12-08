//! The kit against the smallest sample objects, and the form of the keys. No real kind is defined here.

use fs_actor_kinds::conformance::{check_directory, check_kind};
use fs_actor_kinds::{
    AbilityKey, ActorKind, ActorKindKey, KindDirectory, KindGraph, ResolvedKind, TextKey,
};
use fs_kernel_registry::Keyed;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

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

    fn graph(&self) -> KindGraph {
        KindGraph {
            nodes: vec![self.0.key().clone()],
            edges: Vec::new(),
        }
    }
}

#[test]
fn sample_objects_pass_the_kit() {
    let top = kind(ActorKindKey::TOP);
    assert!(check_kind(&Top(top.clone())).is_empty());
    let directory = OnlyTop(ResolvedKind::of(top.clone()));
    let ability = AbilityKey::parse("can-sign").expect("sample key");
    assert!(check_directory(&directory, &[top], &kind("xx.none"), &ability).is_empty());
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
