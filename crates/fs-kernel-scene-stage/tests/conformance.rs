//! The conformance rules of the stage against the fake (and against an engine that does nothing).
//!
//! Pattern: none (tests). Red when the fake breaks a rule, or when the rules stop noticing.
use fs_kernel_fixture_kit::Supported;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Node;
use fs_kernel_scene_stage::conformance::{ConformanceFixture, run_conformance};
use fs_kernel_scene_stage::fake::FakeStageFixture;
use fs_kernel_scene_stage::{Anchor, SceneChange, Signal, Stage};

#[test]
fn the_fake_passes_every_rule() {
    let report = run_conformance(&FakeStageFixture::new());
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.skipped().is_empty(),
        "skipped: {:#?}",
        report.skipped()
    );
    assert!(
        report.checked() >= 39,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.is_complete());
}

#[test]
fn a_second_run_passes_too() {
    let fx = FakeStageFixture::new();
    assert!(run_conformance(&fx).is_complete());
    assert!(run_conformance(&fx).is_complete());
}

/// Accepts everything, remembers nothing, reports nothing.
struct Nothing;

impl Stage for Nothing {
    fn show(&mut self, _scene: &Node) -> Result<(), Refusal> {
        Ok(())
    }
    fn change(&mut self, _changes: &[SceneChange]) -> Result<(), Refusal> {
        Ok(())
    }
    fn signals(&mut self) -> Vec<Signal> {
        Vec::new()
    }
    fn anchors(&mut self) -> Vec<Anchor> {
        Vec::new()
    }
}

struct NothingFixture;

impl ConformanceFixture for NothingFixture {
    fn stage(&self) -> Box<dyn Stage> {
        Box::new(Nothing)
    }
}

#[test]
fn an_engine_that_accepts_everything_fails_and_cannot_cause_signals() {
    let report = run_conformance(&NothingFixture);
    assert!(!report.failures().is_empty(), "no failure was noticed");
    assert!(
        report.skipped().iter().any(|s| s.starts_with("signals")),
        "{:#?}",
        report.skipped()
    );
    assert!(!report.is_complete());
}

/// A fixture that tries to cause a signal and fails: a failed rule, never a quiet skip.
struct Failing(FakeStageFixture);

impl ConformanceFixture for Failing {
    fn stage(&self) -> Box<dyn Stage> {
        self.0.stage()
    }
    fn cause(&self, _stage: &mut dyn Stage, _signal: &Signal) -> Supported {
        Supported::Failed("no engine".to_owned())
    }
}

#[test]
fn a_failed_cause_is_a_failure() {
    let report = run_conformance(&Failing(FakeStageFixture::new()));
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.contains("failed to cause")),
        "{:#?}",
        report.failures()
    );
}
