//! The rows about who acts: persons and seats never match each other, spellings are one, unknown kinds refuse.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{
    ActorId, BindingLevel, Guard, GuardBody, GuardBounds, GuardFamily, GuardProblem, GuardRef,
    GuardTree, ListedActor, PositiveRef, RefusalCode, Refused, StoredActor, StoredBase, StoredTree,
};

use super::drive::{Checks, Drive};
use super::fakes::{FakeFacts, FakeRegistry};
use super::helpers::{name, operator, person, step_for, target};

const ADA: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000a";
const BOB: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000b";

fn listed(who: &[ActorId]) -> GuardRef {
    let who = who.iter().map(ListedActor::from).collect();
    let guard = Guard::new(GuardTree::Leaf(PositiveRef::Listed(who))).expect("a guard");
    GuardRef::new(
        operator("guard.actors", "listed"),
        GuardFamily::Actors,
        BindingLevel::Kind,
        GuardBody::Tree(guard),
    )
}

/// Whether `actor` passes a guard that lists `who`; the floor releases the actor.
fn passes(drive: &dyn Drive, who: &[ActorId], actor: &ActorId) -> bool {
    let registry = FakeRegistry::at(1, vec![listed(who)]);
    let facts = FakeFacts::human(actor.clone());
    drive
        .run(
            &step_for(vec![actor.clone()]),
            &registry,
            &facts,
            &registry.mark(),
            &target(),
        )
        .is_ok()
}

/// Rows 16 to 20.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    let (ada, bob, seat_ada) = (person(ADA), person(BOB), name("ada"));
    report.ensure(
        !passes(drive, std::slice::from_ref(&seat_ada), &ada),
        "door 16: a person is not the seat of the same name (a seat entry never matches a person)",
    );
    report.ensure(
        !passes(drive, std::slice::from_ref(&ada), &seat_ada),
        "door 16: a seat is not the person (a person entry never matches a seat)",
    );
    report.ensure(
        passes(drive, std::slice::from_ref(&ada), &ada),
        "door 16: a person entry passes that person",
    );
    report.ensure(
        !passes(drive, std::slice::from_ref(&ada), &bob),
        "door 16: a person entry passes ONLY that person",
    );
    report.ensure(
        passes(drive, std::slice::from_ref(&seat_ada), &seat_ada),
        "door 16: a seat entry passes that seat",
    );

    report.ensure(
        person("URN:UUID:018F0000-0000-7000-8000-00000000000A") == ada,
        "door 17: two spellings of one person are ONE actor (equal after parse)",
    );
    report.ensure(
        passes(
            drive,
            std::slice::from_ref(&ada),
            &person("URN:UUID:018F0000-0000-7000-8000-00000000000A"),
        ),
        "door 17: a person in another spelling passes the entry of the first spelling",
    );

    let both = StoredTree::Leaf(StoredBase::Listed(vec![
        StoredActor::person("URN:UUID:018F0000-0000-7000-8000-00000000000A"),
        StoredActor::seat("ada"),
    ]));
    let loaded = Guard::from_stored(&both, &GuardBounds::default());
    let again = loaded.as_ref().ok().map(Guard::to_stored);
    let canonical = StoredTree::Leaf(StoredBase::Listed(vec![
        StoredActor::person(ADA),
        StoredActor::seat("ada"),
    ]));
    report.ensure(
        again.as_ref() == Some(&canonical),
        "door 18: the stored form with both variants round-trips (canonical text)",
    );
    report.ensure(
        again.is_some_and(|s| Guard::from_stored(&s, &GuardBounds::default()) == loaded),
        "door 18: a reloaded guard equals the first",
    );

    let pass = FakeRegistry::at(1, vec![]);
    let got = drive.run(
        &step_for(vec![ada.clone()]),
        &pass,
        &FakeFacts::human(ada.clone()),
        &pass.mark(),
        &target(),
    );
    let code = |r: Result<(), Refused>| r.err().map(|r| r.refusal_code());
    report.ensure(
        got.is_ok_and(|p| {
            code(p.check(&target(), pass.revision_now(), &seat_ada))
                == Some(RefusalCode::WrongActor)
        }),
        "door 19: a pass for a person is refused for a seat of the other variant",
    );

    let unknown = StoredTree::Leaf(StoredBase::Listed(vec![StoredActor::Unknown {
        tag: "robot".into(),
    }]));
    report.ensure(
        Guard::from_stored(&unknown, &GuardBounds::default()) == Err(GuardProblem::UnknownActor),
        "door 20: a stored actor with an unknown tag refuses the whole guard at load",
    );
    let bad = StoredTree::Leaf(StoredBase::Listed(vec![StoredActor::person("not an iri")]));
    report.ensure(
        Guard::from_stored(&bad, &GuardBounds::default()) == Err(GuardProblem::BadActor),
        "door 20: a stored actor that does not parse refuses the guard",
    );
    let registry = FakeRegistry::at(
        1,
        vec![GuardRef::new(
            operator("guard.actors", "edited"),
            GuardFamily::Actors,
            BindingLevel::Kind,
            GuardBody::Stored(unknown),
        )],
    );
    let got = drive.run(
        &step_for(vec![ada.clone()]),
        &registry,
        &FakeFacts::human(ada),
        &registry.mark(),
        &target(),
    );
    report.ensure(
        matches!(&got, Err(r) if r.refusal_code() == RefusalCode::GuardMalformed && r.by().instance().to_string() == "edited"),
        "door 20: a registry guard with an unknown actor tag refuses its target, naming the guard",
    );
}
