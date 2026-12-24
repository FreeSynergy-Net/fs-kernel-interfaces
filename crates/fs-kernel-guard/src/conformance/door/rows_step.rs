//! The rows about the step: the floor, the snapshot, the pass, fail closed, levels and vanished guards.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{
    BindingLevel, FactsFailure, GuardBody, GuardFamily, GuardRef, GuardTree, HighWaterMark, Passed,
    PositiveRef, RefusalCode, Refused, RegistryError,
};

use super::Report;
use super::fakes::{Failing, FakeFacts, FakeRegistry};
use super::helpers::{bound, human, member, name, operator, step, target};
use fs_kernel_types::Revision;

fn code(got: &Result<Passed, Refused>) -> Option<RefusalCode> {
    got.as_ref().err().map(Refused::refusal_code)
}

fn ada() -> FakeFacts {
    FakeFacts::human(name("ada"))
}

fn plain(guards: Vec<GuardRef>) -> FakeRegistry {
    FakeRegistry::at(5, guards)
}

/// Rows 6 to 11 and 13.
pub fn run(report: &mut Report) {
    floor_still_applies(report);
    pass_is_bound(report);
    one_snapshot(report);
    fail_closed(report);
    levels_and_two_guards(report);
    vanished(report);
}

fn floor_still_applies(report: &mut Report) {
    let go = |facts: &FakeFacts, released: &[&str]| {
        step(released).evaluate(&plain(vec![]), facts, &HighWaterMark::never(), &target())
    };
    let ai = FakeFacts::ai(name("claude"));
    let rule = "door 6: registry Ok(empty) + an unreleased AI actor is refused (the compiled floor still applies)";
    let got = go(&ai, &["ada"]);
    report.ensure(code(&got) == Some(RefusalCode::FloorRefused), rule);
    report.ensure(
        go(&ai, &["ada", "claude"]).is_ok(),
        "door 6: the same AI released passes the floor",
    );
    report.ensure(
        go(&ada(), &["ada"]).is_ok(),
        "door 6: Ok(empty) is only `no extra guard` for a released human",
    );
}

fn pass_is_bound(report: &mut Report) {
    let registry = plain(vec![bound("g", BindingLevel::Kind, human())]);
    let got = step(&["ada"]).evaluate(&registry, &ada(), &HighWaterMark::never(), &target());
    let Ok(passed) = got else {
        report.fail("door 7: the sample step passes", None);
        return;
    };
    registry.bind(bound("late", BindingLevel::Object, human()));
    let now = registry.revision_now();
    let rule = "door 7: a binding added between step and act: Passed.check refuses; pass of revision N is refused at N+1";
    report.ensure(
        passed
            .check(&target(), now, &name("ada"))
            .err()
            .map(|r| r.refusal_code())
            == Some(RefusalCode::Stale),
        rule,
    );
    let fresh = step(&["ada"]).evaluate(&registry, &ada(), &HighWaterMark::never(), &target());
    let rev = fresh.as_ref().map(Passed::revision).ok();
    report.ensure(
        rev == Some(Revision::read(6)),
        "door 7: a new step reads the new revision",
    );
    report.ensure(
        fresh.is_ok_and(|p| p.check(&target(), Revision::read(6), &name("ada")).is_ok()),
        "door 7: a pass is used at its own revision",
    );
}

fn one_snapshot(report: &mut Report) {
    let registry = plain(vec![bound("g", BindingLevel::Kind, human())]);
    registry.write_after_guards_are_read();
    let got = step(&["ada"]).evaluate(&registry, &ada(), &HighWaterMark::never(), &target());
    report.ensure(
        code(&got) == Some(RefusalCode::Moved),
        "door 8: a revoke between two filters of one step refuses (one snapshot)",
    );
    let guarded = || plain(vec![bound("g", BindingLevel::Kind, member("x"))]);
    let revoked = || FakeFacts::human(name("ada")).revoked_at(6);
    let before =
        step(&["ada"]).evaluate(&guarded(), &revoked(), &HighWaterMark::never(), &target());
    report.ensure(
        before.is_ok(),
        "door 8: a member passes at the revision before the revoke",
    );
    let after = FakeRegistry::at(6, vec![bound("g", BindingLevel::Kind, member("x"))]);
    let got = step(&["ada"]).evaluate(&after, &revoked(), &HighWaterMark::never(), &target());
    report.ensure(
        code(&got) == Some(RefusalCode::Refused),
        "door 8: a revoked member no longer passes on the next revision",
    );
}

fn fail_closed(report: &mut Report) {
    let one = || vec![bound("g", BindingLevel::Kind, human())];
    let run = |registry: &FakeRegistry, facts: &FakeFacts| {
        step(&["ada"]).evaluate(registry, facts, &HighWaterMark::never(), &target())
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

fn levels_and_two_guards(report: &mut Report) {
    let kind_refuses = bound(
        "kind",
        BindingLevel::Kind,
        GuardTree::Leaf(PositiveRef::Listed(vec![name("bob")])),
    );
    let object_passes = bound("object", BindingLevel::Object, human());
    let run = |guards: Vec<GuardRef>| {
        step(&["ada"]).evaluate(&plain(guards), &ada(), &HighWaterMark::never(), &target())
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

fn vanished(report: &mut Report) {
    let guards = || {
        vec![
            bound("a", BindingLevel::Kind, human()),
            bound("b", BindingLevel::Kind, human()),
        ]
    };
    let run = |registry: &FakeRegistry, mark: &HighWaterMark| {
        step(&["ada"]).evaluate(registry, &ada(), mark, &target())
    };
    let mark = HighWaterMark::new(Revision::read(5), 2);
    report.ensure(
        run(&plain(guards()), &mark).is_ok(),
        "door 11: the registry at the mark passes",
    );
    let lost = plain(guards());
    lost.lose_count(1);
    report.ensure(
        code(&run(&lost, &mark)) == Some(RefusalCode::Vanished),
        "door 11: vanished guards (count below the mark) refuse",
    );
    let rolled_back = FakeRegistry::at(4, guards());
    report.ensure(
        code(&run(&rolled_back, &mark)) == Some(RefusalCode::Vanished),
        "door 11: a revision below the mark refuses",
    );
    report.ensure(
        run(&plain(vec![]), &HighWaterMark::never()).is_ok(),
        "door 11: no guards pass only for a store that never had any",
    );
    let wiped = plain(vec![]);
    report.ensure(
        code(&run(&wiped, &mark)) == Some(RefusalCode::Vanished),
        "door 11: an emptied store behind a non-zero mark refuses",
    );
}
