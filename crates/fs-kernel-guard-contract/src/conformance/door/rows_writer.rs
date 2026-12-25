//! The rows about the writer of the mark: forward only, compare and set, birth once, and who gets the decision that calls it.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use fs_kernel_decision::Answer;
use fs_kernel_signing::Digest;
use fs_kernel_types::Revision;

use crate::door::{
    ActorId, FactsFailure, HighWaterMark, HumanDecision, MarkSource, MarkWriteError, MarkWriter,
    Passed, RefusalCode,
};

use super::drive::Checks;
use super::fake_writer::FakeMarkWriter;
use super::fakes::FakeFacts;
use super::helpers::{name, person, target};

const ADA: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000a";
const BOB: &str = "urn:uuid:018f0000-0000-7000-8000-00000000000b";

fn mark(revision: u64, count: u64, word: &str) -> HighWaterMark {
    HighWaterMark::new(Revision::read(revision), count, Digest::of(word.as_bytes()))
}

/// The pass of `actor` as the step makes it.
fn pass(actor: &ActorId) -> Passed {
    Passed::new(target(), Revision::read(1), actor.clone())
}

/// A decision of a human person in person, minted the one way the door mints it. Every call needs a fresh one: the writer
/// consumes it.
fn decision() -> HumanDecision {
    let ada = person(ADA);
    pass(&ada)
        .into_human_decision(&FakeFacts::human(ada))
        .expect("a person who is a human and in person decides")
}

/// Rows 26 and 27. They do not depend on the evaluator; they run once per shell like every row, with the same expectations.
pub fn run(report: &mut Checks) {
    writer_rows(report);
    decision_rows(report);
}

fn writer_rows(report: &mut Checks) {
    let writer = FakeMarkWriter::new();
    report.ensure(
        writer.mark().is_err(),
        "door 26: a writer with no mark yet reads as unreadable (no first-start reading)",
    );
    report.ensure(
        writer.raise(decision(), &HighWaterMark::never(), &mark(1, 1, "a"))
            == Err(MarkWriteError::Conflict),
        "door 26: raise before birth is a conflict (there is no mark to move)",
    );
    report.ensure(
        writer.birth(decision()) == Ok(()) && writer.mark() == Ok(HighWaterMark::never()),
        "door 26: birth writes the mark of a store that never had guards",
    );
    report.ensure(
        writer.birth(decision()) == Err(MarkWriteError::Conflict)
            && writer.mark() == Ok(HighWaterMark::never()),
        "door 26: birth twice refuses and leaves the mark",
    );

    let (first, second) = (mark(1, 1, "a"), mark(2, 0, "b"));
    report.ensure(
        writer.raise(decision(), &HighWaterMark::never(), &first) == Ok(())
            && writer.mark() == Ok(first.clone()),
        "door 26: raise forward from the expected mark writes it and the reader sees it",
    );
    report.ensure(
        writer.raise(decision(), &HighWaterMark::never(), &second) == Err(MarkWriteError::Conflict)
            && writer.mark() == Ok(first.clone()),
        "door 26: a stale expected mark is a conflict and leaves the mark",
    );
    for next in [mark(1, 1, "a"), mark(1, 5, "c"), mark(0, 9, "d")] {
        report.ensure(
            writer.raise(decision(), &first, &next) == Err(MarkWriteError::NotForward)
                && writer.mark() == Ok(first.clone()),
            &format!(
                "door 26: revision {} after revision 1 is not forward (same or lower, whatever the count and digest)",
                next.revision().number()
            ),
        );
    }
    report.ensure(
        writer.raise(decision(), &first, &second) == Ok(()),
        "door 26: a removal (fewer guards) raises the revision and is accepted",
    );
    report.ensure(
        writer.raise(decision(), &second, &mark(u64::MAX, 0, "e"))
            == Err(MarkWriteError::NotForward),
        "door 26: the highest revision is refused, so the mark is never stranded at the top",
    );
}

/// The refusal code of asking for the decision of `actor` with `facts`; `None` when it is given.
fn asked(facts: &FakeFacts, actor: &ActorId) -> Option<RefusalCode> {
    pass(actor)
        .into_human_decision(facts)
        .err()
        .map(|refused| refused.refusal_code())
}

fn decision_rows(report: &mut Checks) {
    let ada = person(ADA);
    let wrong = Some(RefusalCode::WrongActor);
    report.ensure(
        asked(&FakeFacts::human(ada.clone()), &ada).is_none(),
        "door 27: a human person in person gets the decision (nobody else can build one: the type has no public constructor, see its compile-fail tests)",
    );
    report.ensure(
        asked(&FakeFacts::human(name("claude")), &name("claude")) == wrong,
        "door 27: a seat never gets the decision, even when its facts say human and in person",
    );
    report.ensure(
        asked(&FakeFacts::ai(ada.clone()), &ada) == wrong,
        "door 27: a person whose facts say not human does not get the decision",
    );
    report.ensure(
        asked(&FakeFacts::human(person(BOB)), &ada) == wrong,
        "door 27: facts about another actor do not give the decision",
    );
    // Not in person: the door answers `No` for each of these cases from the connection; the fake facts say what the door says.
    for case in [
        "an AI on the person's seat",
        "a run mark on the connection",
        "a bot connection",
        "a module-started or unknown initiator",
        "the connection of another person",
    ] {
        report.ensure(
            asked(&FakeFacts::human(ada.clone()).in_person(Answer::No), &ada) == wrong,
            &format!("door 27: a person who is not in person gets no decision ({case})"),
        );
    }
    report.ensure(
        asked(&FakeFacts::human(ada.clone()).in_person(Answer::Open), &ada) == wrong,
        "door 27: an in-person fact that cannot be told (open) gives no decision",
    );
    report.ensure(
        asked(
            &FakeFacts::human(ada.clone()).unreadable(FactsFailure::Unreadable),
            &ada,
        ) == Some(RefusalCode::GuardFailed),
        "door 27: facts that cannot be read give no decision (fail closed)",
    );
}
