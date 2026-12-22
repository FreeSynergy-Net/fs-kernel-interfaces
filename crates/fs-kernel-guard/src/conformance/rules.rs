//! The rules of the gate.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the gate under test).

use std::panic::{AssertUnwindSafe, catch_unwind};

use fs_kernel_decision::Ruling;
use fs_kernel_interfaces::module::ProgramName;
use fs_kernel_types::CheckedName;

use super::fixture::{GateFixture, Report};
use crate::{
    Allowance, CallAsk, CallId, Gate, GuardMode, GuardReason, PERSON_ANSWER, ParticipantName,
    Refused, Release, RiskClass, Sensitivity,
};

type Answer = Ruling<Allowance, Refused>;

fn name(text: &str) -> ParticipantName {
    ParticipantName::parse(text).expect("a participant name")
}

fn program(text: &str) -> ProgramName {
    ProgramName::parse(text).expect("a program name")
}

fn ask(who: &str, program_name: &str, class: RiskClass, sensitivity: Sensitivity) -> CallAsk {
    let call = CallId::parse("call-1").expect("a call id");
    CallAsk::new(name(who), program(program_name), class, sensitivity, call)
}

fn release(who: &str, class: RiskClass, program_name: &str) -> Release {
    Release::new(name(who), class, program(program_name)).expect("a releasable class")
}

/// The answer of `gate` for `call`; a panic is a failure of `rule`.
fn answer(report: &mut Report, rule: &str, gate: &dyn Gate, call: &CallAsk) -> Option<Answer> {
    let got = catch_unwind(AssertUnwindSafe(|| {
        futures::executor::block_on(gate.decide_async(call))
    }));
    if got.is_err() {
        report.fail(rule, Some("the object under test panicked"));
    }
    got.ok()
}

fn is_no(answer: &Answer, reason: GuardReason) -> bool {
    matches!(answer, Ruling::No(refused) if refused.reason() == reason)
}

fn is_ask(answer: &Answer) -> bool {
    match answer {
        Ruling::NotYet(pending) => {
            let (until, missing) = pending.wake();
            until.is_none()
                && missing.len() == 1
                && missing[0].key().is_some_and(|k| *k == PERSON_ANSWER)
        }
        _ => false,
    }
}

/// One check: `ok(answer)` must hold for the answer of `gate`.
fn expect(
    report: &mut Report,
    rule: &str,
    gate: &dyn Gate,
    call: &CallAsk,
    ok: impl FnOnce(&Answer) -> bool,
) {
    if let Some(got) = answer(report, rule, gate, call) {
        if matches!(got, Ruling::Nothing) {
            // The door treats Nothing as no, but a gate has no business answering it: it says no or asks.
            report.fail(rule, Some("answered Nothing (a gate says no or asks)"));
        } else if ok(&got) {
            report.ensure(true, rule);
        } else {
            report.fail(rule, Some(&format!("answered {got:?}")));
        }
    }
}

const CLASSES: [RiskClass; 7] = [
    RiskClass::Read,
    RiskClass::Add,
    RiskClass::Change,
    RiskClass::Destructive,
    RiskClass::ActsInName,
    RiskClass::Excluded,
    RiskClass::Unknown,
];

/// The releases the rules hold: read, add and change of `claude` in `mail`.
fn all() -> [Release; 3] {
    [
        release("claude", RiskClass::Read, "mail"),
        release("claude", RiskClass::Add, "mail"),
        release("claude", RiskClass::Change, "mail"),
    ]
}

/// Run ALL rules against the gates of `fixture`.
pub fn run_gate_conformance(fixture: &dyn GateFixture) -> Report {
    let mut report = Report::default();
    let all = all();
    stopped(&mut report, fixture, &all);
    nothing_released(&mut report, fixture);
    only_read_released(&mut report, fixture);
    let held = fixture.gate(GuardMode::Open, &all);
    released(&mut report, &*held);
    always_asks(&mut report, &*held);
    excluded(&mut report, &*held);
    sensitive(&mut report, &*held);
    report
}

fn stopped(report: &mut Report, fixture: &dyn GateFixture, all: &[Release]) {
    // Stopped: nothing is allowed and nothing is asked, even what is released.
    let stopped = fixture.gate(GuardMode::Stopped, all);
    for class in CLASSES {
        let rule = format!("gate: stopped refuses {class:?}, released or not");
        let call = ask("claude", "mail", class, Sensitivity::Unmarked);
        expect(report, &rule, &*stopped, &call, |a| {
            is_no(a, GuardReason::STOPPED)
        });
    }
    match fixture.unreadable() {
        Some(gate) => {
            let call = ask("claude", "mail", RiskClass::Read, Sensitivity::Unmarked);
            let rule = "gate: an unreadable state says no or asks, never yes";
            expect(report, rule, &*gate, &call, |a| {
                matches!(a, Ruling::No(_) | Ruling::NotYet(_))
            });
        }
        None => report
            .skip("gate: an unreadable state says no or asks, never yes (no such gate offered)"),
    }
}

fn nothing_released(report: &mut Report, fixture: &dyn GateFixture) {
    let open = GuardMode::Open;
    // Nothing released: refused, not asked.
    let none = fixture.gate(open, &[]);
    for class in CLASSES {
        if class == RiskClass::Excluded {
            continue;
        }
        let rule = format!("gate: nothing released, {class:?} is refused and not asked");
        let call = ask("claude", "mail", class, Sensitivity::Unmarked);
        expect(report, &rule, &*none, &call, |a| {
            is_no(a, GuardReason::NOT_RELEASED)
        });
    }
}

fn only_read_released(report: &mut Report, fixture: &dyn GateFixture) {
    // What a release could cover but nobody released is refused, never asked: a participant cannot flood a person.
    let read_only = fixture.gate(
        GuardMode::Open,
        &[release("claude", RiskClass::Read, "mail")],
    );
    for class in [RiskClass::Add, RiskClass::Change] {
        let rule = format!("gate: only read released, {class:?} is refused and not asked");
        let call = ask("claude", "mail", class, Sensitivity::Unmarked);
        expect(report, &rule, &*read_only, &call, |a| {
            is_no(a, GuardReason::NOT_RELEASED)
        });
    }
}

fn released(report: &mut Report, held: &dyn Gate) {
    // Released: yes, with the class; only for this participant and this program.
    for class in [RiskClass::Read, RiskClass::Add, RiskClass::Change] {
        let rule = format!("gate: a released {class:?} is allowed by release");
        let call = ask("claude", "mail", class, Sensitivity::Unmarked);
        expect(
            report,
            &rule,
            held,
            &call,
            |a| matches!(a, Ruling::Yes(Allowance::ByRelease(c)) if *c == class),
        );
    }
    let other = ask("gemini", "mail", RiskClass::Read, Sensitivity::Unmarked);
    expect(
        report,
        "gate: a release of another participant does not count",
        held,
        &other,
        |a| is_no(a, GuardReason::NOT_RELEASED),
    );
    let elsewhere = ask(
        "claude",
        "calendars",
        RiskClass::Read,
        Sensitivity::Unmarked,
    );
    expect(
        report,
        "gate: a release in another program does not count",
        held,
        &elsewhere,
        |a| is_no(a, GuardReason::NOT_RELEASED),
    );
}

fn always_asks(report: &mut Report, held: &dyn Gate) {
    // Classes that always ask (and unknown): asked when something is released in the program, never allowed.
    for class in [
        RiskClass::Destructive,
        RiskClass::ActsInName,
        RiskClass::Unknown,
    ] {
        let rule = format!("gate: {class:?} is asked every time, never allowed");
        let call = ask("claude", "mail", class, Sensitivity::Unmarked);
        expect(report, &rule, held, &call, is_ask);
    }
}

fn excluded(report: &mut Report, held: &dyn Gate) {
    // Excluded: refused, never asked, whatever is released.
    let call = ask("claude", "mail", RiskClass::Excluded, Sensitivity::Unmarked);
    expect(
        report,
        "gate: excluded is refused, never asked",
        held,
        &call,
        |a| is_no(a, GuardReason::EXCLUDED),
    );
}

fn sensitive(report: &mut Report, held: &dyn Gate) {
    // A read of a sensitive or unknown object asks every time; a read of an unmarked one does not.
    for (sensitivity, asks) in [
        (Sensitivity::Marked, true),
        (Sensitivity::Unknown, true),
        (Sensitivity::Unmarked, false),
    ] {
        let rule = format!(
            "gate: a released read of a {sensitivity:?} object {}",
            if asks { "asks" } else { "goes ahead" }
        );
        let call = ask("claude", "mail", RiskClass::Read, sensitivity);
        expect(report, &rule, held, &call, |a| {
            if asks {
                is_ask(a)
            } else {
                matches!(a, Ruling::Yes(_))
            }
        });
    }
}
