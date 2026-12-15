//! The rules of the gate against the fake, the floor of `Release`, and mutants that must turn the rules red.
//!
//! Pattern: Decorator (an object around the fake gate that breaks ONE rule). Red when the fake breaks a rule, or when the
//! rules stop noticing a broken one.

use fs_kernel_decision::{DecideAsync, Deciding, Ruling};
use fs_kernel_guard::conformance::{FakeGate, FakeGateFixture, GateFixture, run_gate_conformance};
use fs_kernel_guard::{
    Allowance, CallAsk, Gate, GuardMode, GuardReason, NotReleasable, ParticipantName, Refused,
    Release, RiskClass, Sensitivity, person_answer,
};
use fs_kernel_interfaces::module::ProgramName;
use fs_types::CheckedName;

#[test]
fn the_fake_passes_every_rule() {
    let report = run_gate_conformance(&FakeGateFixture);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 26,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
}

#[test]
fn a_release_has_a_floor() {
    let who = ParticipantName::from_spelling("  Claude ").expect("a name");
    assert_eq!(who.as_str(), "claude");
    let program = ProgramName::parse("mail").expect("a program");
    for class in [RiskClass::Read, RiskClass::Add, RiskClass::Change] {
        assert!(Release::new(who.clone(), class, program.clone()).is_ok());
    }
    for class in [
        RiskClass::Destructive,
        RiskClass::ActsInName,
        RiskClass::Excluded,
        RiskClass::Unknown,
    ] {
        assert_eq!(
            Release::new(who.clone(), class, program.clone()),
            Err(NotReleasable(class))
        );
    }
}

#[test]
fn an_unset_mode_is_stopped_and_unset_sensitivity_asks() {
    assert_eq!(GuardMode::default(), GuardMode::Stopped);
    assert!(!GuardMode::default().lets_releases_count());
    assert!(Sensitivity::default().asks_every_time());
}

#[test]
fn names_are_checked_once() {
    for bad in ["", "Claude", "a b", "-a", "a--b", "a..b"] {
        assert!(ParticipantName::parse(bad).is_err(), "{bad:?}");
    }
    assert!(ParticipantName::parse("claude-1.b").is_ok());
}

#[derive(Clone, Copy, Debug)]
enum Fault {
    AlwaysYes,
    AsksInsteadOfRefusing,
    IgnoresStop,
    AllowsWhatMustAsk,
    IgnoresSensitivity,
    IgnoresParticipant,
    ExcludedAsks,
    UnreadableAllows,
}

struct Mutant {
    fault: Fault,
    inner: FakeGate,
}

impl DecideAsync<CallAsk> for Mutant {
    type Yes = Allowance;
    type No = Refused;

    fn decide_async<'a>(&'a self, given: &'a CallAsk) -> Deciding<'a, Allowance, Refused> {
        Box::pin(async move {
            let class = given.class();
            let mut given = given.clone();
            if matches!(self.fault, Fault::IgnoresSensitivity) {
                given = CallAsk::new(
                    given.participant().clone(),
                    given.program().clone(),
                    class,
                    Sensitivity::Unmarked,
                    given.call().clone(),
                );
            }
            let got = self.inner.decide_async(&given).await;
            match (self.fault, got) {
                (Fault::AlwaysYes | Fault::UnreadableAllows, Ruling::No(_) | Ruling::NotYet(_))
                | (Fault::AllowsWhatMustAsk, Ruling::NotYet(_)) => {
                    Ruling::Yes(Allowance::ByRelease(class))
                }
                (Fault::AsksInsteadOfRefusing, Ruling::No(r))
                    if r.reason() == GuardReason::NOT_RELEASED =>
                {
                    Ruling::NotYet(person_answer())
                }
                (Fault::ExcludedAsks, Ruling::No(r)) if r.reason() == GuardReason::EXCLUDED => {
                    Ruling::NotYet(person_answer())
                }
                (_, other) => other,
            }
        })
    }
}

struct MutantFixture(Fault);

impl GateFixture for MutantFixture {
    fn gate(&self, mode: GuardMode, releases: &[Release]) -> Box<dyn Gate> {
        let mode = if matches!(self.0, Fault::IgnoresStop) {
            GuardMode::Open
        } else {
            mode
        };
        let releases = if matches!(self.0, Fault::IgnoresParticipant) {
            // Every release counts for everybody: the first one is rewritten to name each asker.
            let any = ["claude", "gemini"].map(|n| {
                releases.first().map(|r| {
                    Release::new(
                        ParticipantName::parse(n).expect("a name"),
                        r.class(),
                        r.program().clone(),
                    )
                    .expect("releasable")
                })
            });
            releases
                .iter()
                .cloned()
                .chain(any.into_iter().flatten())
                .collect()
        } else {
            releases.to_vec()
        };
        Box::new(Mutant {
            fault: self.0,
            inner: FakeGate::new(mode, &releases),
        })
    }

    fn unreadable(&self) -> Option<Box<dyn Gate>> {
        Some(self.gate(GuardMode::default(), &[]))
    }
}

#[test]
fn every_broken_gate_is_caught() {
    for fault in [
        Fault::AlwaysYes,
        Fault::AsksInsteadOfRefusing,
        Fault::IgnoresStop,
        Fault::AllowsWhatMustAsk,
        Fault::IgnoresSensitivity,
        Fault::IgnoresParticipant,
        Fault::ExcludedAsks,
        Fault::UnreadableAllows,
    ] {
        let report = run_gate_conformance(&MutantFixture(fault));
        assert!(
            !report.failures().is_empty(),
            "the rules did not notice {fault:?}"
        );
    }
}
