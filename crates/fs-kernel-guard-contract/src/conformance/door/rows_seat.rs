//! The rows about the kind of a seat: the floor judges by kind, allow-lists match by name only, the kind is checked once.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{
    ActorId, BindingLevel, Guard, GuardBody, GuardFamily, GuardProblem, GuardRef, GuardTree,
    PositiveRef, RefusalCode, StoredActor, StoredBase, StoredTree,
};

use super::drive::{Checks, Drive};
use super::fake_kinds::FakeKindDirectory;
use super::fakes::{FakeFacts, FakeFloor, FakeRegistry};
use super::helpers::{entry, key, name, operator, person, plain, seat_of_kind, target};
use crate::ParticipantName;
use crate::door::Evaluator;
use fs_kernel_types::CheckedName as _;

const ADA: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000a";

/// The code of a seat's step through an empty registry: the floor alone decides. `released` lists the actors the floor releases.
fn floor_code(drive: &dyn Drive, actor: &ActorId, released: Vec<ActorId>) -> Option<RefusalCode> {
    let registry = FakeRegistry::at(1, vec![]);
    let evaluator = Evaluator::new(Box::new(FakeFloor::releasing(
        operator("guard.floor", "actors"),
        released,
    )));
    drive
        .run(
            &evaluator,
            &registry,
            &FakeFacts::ai(actor.clone()),
            &registry.mark(),
            &target(),
        )
        .err()
        .map(|refused| refused.refusal_code())
}

/// Whether `actor` passes a guard that lists the seat entries `who`; the floor releases the actor.
fn passes(drive: &dyn Drive, who: &[&str], actor: &ActorId) -> bool {
    let guard = Guard::new(GuardTree::Leaf(PositiveRef::Listed(
        who.iter().map(|word| entry(word)).collect(),
    )))
    .expect("a guard");
    let registry = FakeRegistry::at(
        1,
        vec![GuardRef::new(
            operator("guard.actors", "listed"),
            GuardFamily::Actors,
            BindingLevel::Kind,
            GuardBody::Tree(guard),
        )],
    );
    let evaluator = Evaluator::new(Box::new(FakeFloor::releasing(
        operator("guard.floor", "actors"),
        vec![actor.clone()],
    )));
    drive
        .run(
            &evaluator,
            &registry,
            &FakeFacts::human(actor.clone()),
            &registry.mark(),
            &target(),
        )
        .is_ok()
}

/// Rows 22 to 25.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    let (ai, bot) = (name("claude"), plain("claude"));
    report.ensure(
        floor_code(drive, &ai, vec![]) == Some(RefusalCode::FloorRefused),
        "door 22: a seat of the kind ai that is not released is refused by the floor",
    );
    report.ensure(
        floor_code(drive, &ai, vec![ai.clone()]).is_none(),
        "door 22: the same ai seat, released, passes the floor",
    );
    report.ensure(
        floor_code(drive, &bot, vec![]).is_none(),
        "door 22: a seat of a kind that is no ai passes the floor without a release",
    );
    let helper = seat_of_kind("helper", &key("test.helper-ai"));
    report.ensure(
        floor_code(drive, &helper, vec![]) == Some(RefusalCode::FloorRefused),
        "door 22: a kind that extends ai is an ai: refused while it is not released",
    );

    let released_name = [ai.clone()];
    report.ensure(
        passes(drive, &["claude"], &ai)
            && passes(drive, &["claude"], &bot)
            && passes(drive, &["claude"], &helper_named("claude")),
        "door 23: an allow-list entry matches a seat of every kind that has the name",
    );
    report.ensure(
        !passes(drive, &["other"], &bot) && !passes(drive, &["other"], &released_name[0]),
        "door 23: an allow-list entry does not match another name",
    );
    report.ensure(
        !passes(drive, &["claude"], &person(ADA)),
        "door 23: a seat entry never matches a person",
    );

    let directory = FakeKindDirectory::standard();
    let who = || ParticipantName::parse("claude").expect("a name");
    report.ensure(
        ActorId::seat_of(&directory, who(), &key("core.unheard-of"))
            == Err(GuardProblem::UnknownSeatKind),
        "door 24: a seat of a kind the data does not know is never made",
    );
    report.ensure(
        ActorId::seat_of(&directory, who(), &key("core.bot")).is_ok(),
        "door 24: a seat of a known kind is made",
    );
    report.ensure(
        ActorId::seat_of(
            &directory,
            who(),
            &fs_kernel_actor_kinds::ActorKindKey::ai(),
        ) != ActorId::seat_of(&directory, who(), &key("core.bot")),
        "door 24: the same name with another kind is another actor (the kind is part of who acts)",
    );

    let guard =
        Guard::new(GuardTree::Leaf(PositiveRef::Listed(vec![entry("claude")]))).expect("a guard");
    let stored = StoredTree::Leaf(StoredBase::Listed(vec![StoredActor::seat("claude")]));
    report.ensure(
        guard.to_stored() == stored,
        "door 25: a stored guard names a seat by name only (no kind in the stored form)",
    );
    report.ensure(
        Guard::from_stored(&stored, &crate::door::GuardBounds::default()) == Ok(guard),
        "door 25: a stored seat entry loads back to the entry of the name",
    );
}

/// A seat named `word` of the kind that extends ai.
fn helper_named(word: &str) -> ActorId {
    seat_of_kind(word, &key("test.helper-ai"))
}
