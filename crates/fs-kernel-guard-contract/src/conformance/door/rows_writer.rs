//! The rows about the writer of the mark: forward only, compare and set, birth once, and who can call it.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use fs_kernel_interfaces::module::{Actor, Caller, Context, Initiator};
use fs_kernel_signing::Digest;
use fs_kernel_types::{BasicValue as _, PersonArt, PersonRef, Reference, Revision};

use crate::door::{
    HighWaterMark, HumanDecision, MarkSource, MarkWriteError, MarkWriter, Passed, RefusalCode,
};

use super::drive::Checks;
use super::fake_writer::FakeMarkWriter;
use super::fakes::FakeFacts;
use super::helpers::{name, person, target};

const ADA: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000a";

fn mark(revision: u64, count: u64, word: &str) -> HighWaterMark {
    HighWaterMark::new(Revision::read(revision), count, Digest::of(word.as_bytes()))
}

/// The connection of the person `ada` that the door holds: a person acting themselves.
fn in_person() -> Context {
    Context::from_connection(
        Caller::Connection(fs_kernel_os::link::Caller::in_process()),
        Actor::Person,
        PersonRef {
            id: Reference::parse(ADA).expect("an id"),
            art: PersonArt::Person,
            abzug: None,
        },
    )
}

/// The decision of a human person in person, minted the one way the door mints it.
fn decision() -> HumanDecision {
    let ada = person(ADA);
    Passed::new(target(), Revision::read(1), ada.clone())
        .into_human_decision(&FakeFacts::human(ada), &in_person())
        .expect("a person who is a human and in person decides")
}

/// Rows 26 and 27. They do not depend on the evaluator; they run once per shell like every row, with the same expectations.
pub fn run(report: &mut Checks) {
    let decision = decision();
    let writer = FakeMarkWriter::new();
    report.ensure(
        writer.mark().is_err(),
        "door 26: a writer with no mark yet reads as unreadable (no first-start reading)",
    );
    report.ensure(
        writer.raise(&decision, &HighWaterMark::never(), &mark(1, 1, "a"))
            == Err(MarkWriteError::Conflict),
        "door 26: raise before birth is a conflict (there is no mark to move)",
    );
    report.ensure(
        writer.birth(&decision) == Ok(()) && writer.mark() == Ok(HighWaterMark::never()),
        "door 26: birth writes the mark of a store that never had guards",
    );
    report.ensure(
        writer.birth(&decision) == Err(MarkWriteError::Conflict)
            && writer.mark() == Ok(HighWaterMark::never()),
        "door 26: birth twice refuses and leaves the mark",
    );

    let (first, second) = (mark(1, 1, "a"), mark(2, 0, "b"));
    report.ensure(
        writer.raise(&decision, &HighWaterMark::never(), &first) == Ok(())
            && writer.mark() == Ok(first.clone()),
        "door 26: raise forward from the expected mark writes it and the reader sees it",
    );
    report.ensure(
        writer.raise(&decision, &HighWaterMark::never(), &second) == Err(MarkWriteError::Conflict)
            && writer.mark() == Ok(first.clone()),
        "door 26: a stale expected mark is a conflict and leaves the mark",
    );
    for next in [mark(1, 1, "a"), mark(1, 5, "c"), mark(0, 9, "d")] {
        report.ensure(
            writer.raise(&decision, &first, &next) == Err(MarkWriteError::NotForward)
                && writer.mark() == Ok(first.clone()),
            &format!(
                "door 26: revision {} after revision 1 is not forward (same or lower, whatever the count and digest)",
                next.revision().number()
            ),
        );
    }
    report.ensure(
        writer.raise(&decision, &first, &second) == Ok(()),
        "door 26: a removal (fewer guards) raises the revision and is accepted",
    );
    let top = mark(u64::MAX, 0, "e");
    report.ensure(
        writer.raise(&decision, &second, &top) == Err(MarkWriteError::NotForward),
        "door 26: the highest revision is refused, so the mark is never stranded at the top",
    );

    who_gets_the_decision(report);
}

/// Row 27.
fn who_gets_the_decision(report: &mut Checks) {
    let seat = Passed::new(target(), Revision::read(1), name("claude"));
    let ada = person(ADA);
    let by_person = |facts: &FakeFacts, actor: &crate::door::ActorId| {
        Passed::new(target(), Revision::read(1), actor.clone())
            .into_human_decision(facts, &in_person())
            .map_err(|refused| refused.refusal_code())
            .err()
    };
    report.ensure(
        seat.into_human_decision(&FakeFacts::human(name("claude")), &in_person())
            .is_err_and(|refused| refused.refusal_code() == RefusalCode::WrongActor),
        "door 27: a seat never gets the decision, even when its facts say human",
    );
    report.ensure(
        by_person(&FakeFacts::ai(ada.clone()), &ada) == Some(RefusalCode::WrongActor),
        "door 27: a person whose facts say not human does not get the decision",
    );
    report.ensure(
        by_person(
            &FakeFacts::human(person("urn:uuid:018f0000-0000-7000-8000-00000000000b")),
            &ada,
        ) == Some(RefusalCode::WrongActor),
        "door 27: facts about another actor do not give the decision",
    );
    report.ensure(
        by_person(
            &FakeFacts::human(ada.clone()).unreadable(crate::door::FactsFailure::Unreadable),
            &ada,
        ) == Some(RefusalCode::GuardFailed),
        "door 27: facts that cannot be read give no decision (fail closed)",
    );
    let mut not_in_person = |context: Context, why: &str| {
        report.ensure(
            Passed::new(target(), Revision::read(1), ada.clone())
                .into_human_decision(&FakeFacts::human(ada.clone()), &context)
                .is_err_and(|refused| refused.refusal_code() == RefusalCode::WrongActor),
            &format!("door 27: a person who is not in person gets no decision ({why})"),
        );
    };
    not_in_person(in_person().as_ai(), "an AI on the person's seat");
    not_in_person(
        in_person().started_by(Initiator::Module),
        "started by a module",
    );
    not_in_person(
        in_person().started_by(Initiator::Unknown),
        "an unknown initiator",
    );
    not_in_person(
        Context::from_connection(
            Caller::Connection(fs_kernel_os::link::Caller::in_process()),
            Actor::Bot,
            in_person().person().clone(),
        ),
        "a bot's connection",
    );
    not_in_person(
        Context::from_connection(
            Caller::Connection(fs_kernel_os::link::Caller::in_process()),
            Actor::Person,
            PersonRef {
                id: Reference::parse("urn:uuid:018f0000-0000-7000-8000-00000000000b")
                    .expect("an id"),
                art: PersonArt::Person,
                abzug: None,
            },
        ),
        "the connection of another person",
    );
    report.ensure(
        by_person(&FakeFacts::human(ada.clone()), &ada).is_none(),
        "door 27: a human person gets the decision (a caller cannot form one: the type has no public constructor, see its compile-fail tests)",
    );
}
