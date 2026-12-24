//! The rows about the step: the floor, the snapshot, the pass, fail closed, levels and vanished guards.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{BindingLevel, GuardRef, Passed, RefusalCode, Refused};

use super::drive::{Checks, Drive};
use super::fakes::{FakeFacts, FakeRegistry};
use super::helpers::{bound, human, member, name, object_target, step, target};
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
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    floor_still_applies(report, drive);
    pass_is_bound(report, drive);
    object_pass_is_bound(report, drive);
    one_snapshot(report, drive);
}

fn floor_still_applies(report: &mut Checks, drive: &dyn Drive) {
    let go = |facts: &FakeFacts, released: &[&str]| {
        let reg = plain(vec![]);
        drive.run(&step(released), &reg, facts, &reg.mark(), &target())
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

fn pass_is_bound(report: &mut Checks, drive: &dyn Drive) {
    let registry = plain(vec![bound("g", BindingLevel::Kind, human())]);
    let got = drive.run(
        &step(&["ada"]),
        &registry,
        &ada(),
        &registry.mark(),
        &target(),
    );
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
    let fresh = drive.run(
        &step(&["ada"]),
        &registry,
        &ada(),
        &registry.mark(),
        &target(),
    );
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

fn object_pass_is_bound(report: &mut Checks, drive: &dyn Drive) {
    let registry = plain(vec![bound("g", BindingLevel::Object, human())]);
    let got = drive.run(
        &step(&["ada"]),
        &registry,
        &ada(),
        &registry.mark(),
        &object_target(1),
    );
    let Ok(passed) = got else {
        report.fail("door 7: the object step passes", None);
        return;
    };
    let rev = registry.revision_now();
    let code = |r: Result<(), Refused>| r.err().map(|r| r.refusal_code());
    report.ensure(
        code(passed.check(&object_target(2), rev, &name("ada"))) == Some(RefusalCode::WrongTarget),
        "door 7: a pass for object A is refused for object B with the same marks",
    );
    let again = drive.run(
        &step(&["ada"]),
        &registry,
        &ada(),
        &registry.mark(),
        &object_target(1),
    );
    report.ensure(
        again.is_ok_and(|p| p.check(&object_target(1), rev, &name("ada")).is_ok()),
        "door 7: a pass for object A holds for object A",
    );
}

fn one_snapshot(report: &mut Checks, drive: &dyn Drive) {
    let registry = plain(vec![bound("g", BindingLevel::Kind, human())]);
    registry.write_after_guards_are_read();
    let got = drive.run(
        &step(&["ada"]),
        &registry,
        &ada(),
        &registry.mark(),
        &target(),
    );
    report.ensure(
        code(&got) == Some(RefusalCode::Moved),
        "door 8: a revoke between two filters of one step refuses (one snapshot)",
    );
    let guarded = || plain(vec![bound("g", BindingLevel::Kind, member("x"))]);
    let revoked = || FakeFacts::human(name("ada")).revoked_at(6);
    let reg = guarded();
    let before = drive.run(&step(&["ada"]), &reg, &revoked(), &reg.mark(), &target());
    report.ensure(
        before.is_ok(),
        "door 8: a member passes at the revision before the revoke",
    );
    let after = FakeRegistry::at(6, vec![bound("g", BindingLevel::Kind, member("x"))]);
    let got = drive.run(
        &step(&["ada"]),
        &after,
        &revoked(),
        &after.mark(),
        &target(),
    );
    report.ensure(
        code(&got) == Some(RefusalCode::Refused),
        "door 8: a revoked member no longer passes on the next revision",
    );
}
