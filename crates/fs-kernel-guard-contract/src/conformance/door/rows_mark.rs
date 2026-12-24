//! The rows about the mark source: a read error refuses, every call reads fresh.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{MarkReadError, RefusalCode, Refused};

use super::drive::{Checks, Drive};
use super::fakes::FakeFacts;
use super::fakes::{FakeMarkSource, FakeRegistry};
use super::helpers::{bound, human, name, step, target};
use crate::door::BindingLevel;

fn code(got: &Result<crate::door::Passed, Refused>) -> Option<RefusalCode> {
    got.as_ref().err().map(Refused::refusal_code)
}

/// Rows 14 and 15.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    let registry = FakeRegistry::at(5, vec![bound("g", BindingLevel::Kind, human())]);
    let facts = FakeFacts::human(name("ada"));
    let go = |source: &FakeMarkSource| {
        drive.run_from(&step(&["ada"]), &registry, &facts, source, &target())
    };

    let source = FakeMarkSource::holding(registry.mark());
    report.ensure(
        go(&source).is_ok(),
        "door 14: a source that holds the right mark passes",
    );

    for error in [MarkReadError::Unreadable, MarkReadError::Malformed] {
        source.fail(error);
        report.ensure(
            code(&go(&source)) == Some(RefusalCode::MarkUnreadable),
            &format!("door 14: a mark read error ({error:?}) refuses"),
        );
    }

    // Fresh at every call: a change of the mark is seen by the very next call, in both directions (nothing is cached).
    source.set(registry.mark());
    report.ensure(
        go(&source).is_ok(),
        "door 15: after the error the source reads again and passes",
    );
    registry.bind(bound("late", BindingLevel::Kind, human()));
    report.ensure(
        code(&go(&source)) == Some(RefusalCode::Vanished),
        "door 15: the store changed, the mark did not: the stale mark is read and refuses",
    );
    source.set(registry.mark());
    report.ensure(
        go(&source).is_ok(),
        "door 15: the mark rewritten by the command is read at the next call and passes",
    );
    report.ensure(
        source.reads() >= 5,
        "door 15: every call read the source (no copy kept)",
    );
}
