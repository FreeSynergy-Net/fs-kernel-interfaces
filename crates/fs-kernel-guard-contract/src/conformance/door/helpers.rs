//! Small builders the rows share.
//!
//! Pattern: Object Mother - one place that makes the sample names, targets and bound guards.

use fs_kernel_decision::OperatorKind;
use fs_kernel_types::CheckedName;
use fs_kernel_types::contract_name::{CommandKey, KindName};

use crate::ParticipantName;
use crate::door::{
    ActorId, BindingLevel, Evaluator, GroupName, Guard, GuardBody, GuardFamily, GuardRef,
    GuardTree, InstanceName, OperatorRef, PositiveRef, StoredActor, StoredTree,
};

use super::fakes::FakeFloor;

pub fn name(word: &str) -> ActorId {
    ActorId::seat(ParticipantName::parse(word).expect("a participant name"))
}

/// A person with the id text `id` (any spelling of the reference).
pub fn person(id: &str) -> ActorId {
    StoredActor::person(id).parse().expect("a person")
}

pub fn group(word: &str) -> GroupName {
    GroupName::parse(word).expect("a group name")
}

pub fn target() -> crate::door::Target {
    crate::door::Target::capability(
        CommandKey::parse("note.update").expect("a key"),
        KindName::parse("Note").expect("a kind"),
    )
}

/// An object target: the same capability, kind and marks for every `id`, so only the object differs.
pub fn object_target(id: u8) -> crate::door::Target {
    let mut bytes = [0_u8; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    bytes[15] = id;
    crate::door::Target::object(
        CommandKey::parse("note.update").expect("a key"),
        KindName::parse("Note").expect("a kind"),
        fs_kernel_types::ObjectId(bytes),
        vec![fs_kernel_types::contract_name::MarkName::parse("shared").expect("a mark")],
    )
}

pub fn operator(kind: &'static str, instance: &str) -> OperatorRef {
    OperatorRef::new(
        OperatorKind::fixed(kind),
        InstanceName::parse(instance).expect("an instance"),
    )
}

pub fn human() -> GuardTree {
    GuardTree::Leaf(PositiveRef::Human)
}

pub fn member(word: &str) -> GuardTree {
    GuardTree::Leaf(PositiveRef::MemberOf(group(word)))
}

pub fn active(word: &str) -> GuardTree {
    GuardTree::Leaf(PositiveRef::ActiveMemberOf(group(word)))
}

/// A bound guard of the actors family from a tree that must be valid.
pub fn bound(instance: &str, level: BindingLevel, tree: GuardTree) -> GuardRef {
    let guard = Guard::new(tree).expect("a valid guard");
    GuardRef::new(
        operator("guard.actors", instance),
        GuardFamily::Actors,
        level,
        GuardBody::Tree(guard),
    )
}

/// A bound guard from a stored tree (not checked until the step loads it).
pub fn stored(instance: &str, tree: StoredTree) -> GuardRef {
    GuardRef::new(
        operator("guard.actors", instance),
        GuardFamily::Actors,
        BindingLevel::Kind,
        GuardBody::Stored(tree),
    )
}

/// A step whose floor releases exactly these actors.
pub fn step_for(released: Vec<ActorId>) -> Evaluator {
    Evaluator::new(Box::new(FakeFloor::releasing(
        operator("guard.floor", "actors"),
        released,
    )))
}

/// A step whose floor releases exactly the seats `released`.
pub fn step(released: &[&str]) -> Evaluator {
    let released = released.iter().map(|w| name(w)).collect();
    Evaluator::new(Box::new(FakeFloor::releasing(
        operator("guard.floor", "actors"),
        released,
    )))
}
