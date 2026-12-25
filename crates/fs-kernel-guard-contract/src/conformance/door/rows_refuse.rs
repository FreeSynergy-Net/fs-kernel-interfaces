//! The rows about refusing: fail closed, the levels, two guards and vanished guards.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{
    BindingLevel, Differed, FactsFailure, GuardBody, GuardFamily, GuardRef, GuardTree,
    HighWaterMark, Passed, PositiveRef, RefusalCode, Refused, RegistryError,
};

use super::drive::{Checks, Drive};
use super::fakes::{Failing, FakeFacts, FakeRegistry};
use super::helpers::{bound, entry, human, member, name, operator, step, target};

fn code(got: &Result<Passed, Refused>) -> Option<RefusalCode> {
    got.as_ref().err().map(Refused::refusal_code)
}

fn ada() -> FakeFacts {
    FakeFacts::human(name("ada"))
}

fn plain(guards: Vec<GuardRef>) -> FakeRegistry {
    FakeRegistry::at(5, guards)
}

/// Rows 9, 10, 11 and 13.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    fail_closed(report, drive);
    levels_and_two_guards(report, drive);
    vanished(report, drive);
}

fn fail_closed(report: &mut Checks, drive: &dyn Drive) {
    let one = || vec![bound("g", BindingLevel::Kind, human())];
    let run = |registry: &FakeRegistry, facts: &FakeFacts| {
        drive.run(
            &step(&["ada"]),
            registry,
            facts,
            &registry.mark(),
            &target(),
        )
    };
    let cases = [
        (
            Failing::Revision(RegistryError::Unreadable),
            RefusalCode::RegistryUnreadable,
        ),
        (
            Failing::Guards(RegistryError::Unreadable),
            RefusalCode::RegistryUnreadable,
        ),
        (
            Failing::Count(RegistryError::NotReady),
            RefusalCode::RegistryNotReady,
        ),
        (
            Failing::Guards(RegistryError::TimedOut),
            RefusalCode::RegistryTimedOut,
        ),
        (Failing::Panics, RefusalCode::RegistryUnreadable),
    ];
    for (failing, expected) in cases {
        let registry = plain(one());
        registry.fail(failing);
        let rule = format!("door 9: {failing:?} refuses with {expected:?}");
        report.ensure(code(&run(&registry, &ada())) == Some(expected), &rule);
    }
    let unknown = GuardRef::new(
        operator("guard.mystery", "m"),
        GuardFamily::Kernel,
        BindingLevel::Kind,
        GuardBody::UnknownKind,
    );
    report.ensure(
        code(&run(&plain(vec![unknown]), &ada())) == Some(RefusalCode::UnknownKind),
        "door 9: an unknown guard kind refuses",
    );
    let timed = ada().unreadable(FactsFailure::TimedOut);
    report.ensure(
        code(&run(&plain(one()), &timed)) == Some(RefusalCode::GuardFailed),
        "door 9: a fact that times out refuses",
    );
    let panics = ada().panicking();
    report.ensure(
        code(&run(&plain(one()), &panics)) == Some(RefusalCode::GuardFailed),
        "door 9: a guard that panics refuses",
    );
    let open = FakeFacts::human(name("ada")).revoked_at(0);
    let top = GuardTree::Leaf(PositiveRef::Human);
    report.ensure(
        run(&plain(vec![bound("h", BindingLevel::Kind, top)]), &open).is_ok(),
        "door 9: sanity: a human passes a human guard",
    );
}

fn levels_and_two_guards(report: &mut Checks, drive: &dyn Drive) {
    let kind_refuses = bound(
        "kind",
        BindingLevel::Kind,
        GuardTree::Leaf(PositiveRef::Listed(vec![entry("bob")])),
    );
    let object_passes = bound("object", BindingLevel::Object, human());
    let run = |guards: Vec<GuardRef>| {
        let reg = plain(guards);
        drive.run(&step(&["ada"]), &reg, &ada(), &reg.mark(), &target())
    };
    let got = run(vec![kind_refuses.clone(), object_passes.clone()]);
    report.ensure(
        code(&got) == Some(RefusalCode::Refused),
        "door 10: an object-level pass does not lift a kind-level refuse",
    );
    report.ensure(
        matches!(&got, Err(r) if r.by().instance().to_string() == "kind"),
        "door 10: the refusal names the kind-level guard",
    );
    let reversed = run(vec![object_passes.clone(), kind_refuses.clone()]);
    report.ensure(
        code(&reversed) == Some(RefusalCode::Refused),
        "door 13: two guards, refuse wins, in either order",
    );
    let both_pass = run(vec![
        object_passes,
        bound("kind2", BindingLevel::Kind, member("x")),
    ]);
    report.ensure(both_pass.is_ok(), "door 13: two guards that both pass pass");
}

fn vanished(report: &mut Checks, drive: &dyn Drive) {
    let guards = || {
        vec![
            bound("a", BindingLevel::Kind, human()),
            bound("b", BindingLevel::Kind, human()),
        ]
    };
    let run = |registry: &FakeRegistry, mark: &HighWaterMark| {
        drive.run(&step(&["ada"]), registry, &ada(), mark, &target())
    };
    let refused = |got: &Result<Passed, Refused>| code(got) == Some(RefusalCode::Vanished);
    let registry = plain(guards());
    let mark = registry.mark();
    report.ensure(
        run(&registry, &mark).is_ok(),
        "door 11: the store equal to the mark passes",
    );
    // A human removal: the command lowers the count, raises the revision and writes the mark with it.
    let removal = plain(guards());
    let written = removal.remove_by_command(1);
    report.ensure(
        run(&removal, &written).is_ok(),
        "door 11: a human removal passes (the command wrote the new mark with its change)",
    );
    report.ensure(
        refused(&run(&removal, &mark)),
        "door 11: the same removal against the OLD mark refuses (the mark is not adopted from the store)",
    );
    let silent = plain(guards());
    silent.delete_silently(1);
    report.ensure(
        refused(&run(&silent, &mark)),
        "door 11: a silent delete refuses (count below the mark)",
    );
    let swapped = plain(guards());
    swapped.swap_silently(
        1,
        bound(
            "b",
            BindingLevel::Kind,
            GuardTree::Or(vec![human(), member("x")]),
        ),
    );
    report.ensure(
        refused(&run(&swapped, &mark)),
        "door 11: a swap at the same count refuses (the digest differs)",
    );
    let rolled_back = FakeRegistry::at(4, guards());
    report.ensure(
        refused(&run(&rolled_back, &mark)),
        "door 11: a rollback (revision below the mark) refuses",
    );
    let raised = plain(guards());
    raised.write();
    report.ensure(
        refused(&run(&raised, &mark)),
        "door 11: a revision raised without the command refuses",
    );
    let empty = FakeRegistry::at(0, vec![]);
    report.ensure(
        run(&empty, &HighWaterMark::never()).is_ok(),
        "door 11: no guards pass for a store that never had any",
    );
    // Each mismatch names the part that differed, the code stays Vanished.
    let part = |got: &Result<Passed, Refused>| got.as_ref().err().and_then(Refused::differed);
    report.ensure(
        part(&run(&rolled_back, &mark)) == Some(Differed::Revision),
        "door 11: a rollback names the revision",
    );
    report.ensure(
        part(&run(&raised, &mark)) == Some(Differed::Revision),
        "door 11: an unwritten revision names the revision",
    );
    report.ensure(
        part(&run(&silent, &mark)) == Some(Differed::Count),
        "door 11: a silent delete names the count",
    );
    report.ensure(
        part(&run(&swapped, &mark)) == Some(Differed::Digest),
        "door 11: a swap names the digest",
    );
    let wiped = FakeRegistry::at(5, vec![]);
    report.ensure(
        refused(&run(&wiped, &mark)),
        "door 11: an emptied store behind a non-zero mark refuses",
    );
    // Ok(empty) for ONE target stays legitimate with a non-zero mark: the store (and its mark) are consistent.
    report.ensure(
        run(&plain(guards()), &mark).is_ok(),
        "door 11: a target with no extra guard is not a vanish",
    );
}
