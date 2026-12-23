//! The conformance rules of `Calls` against the fake, `TasksCalls` (the one real implementor) and fixtures that offer less.
//!
//! Pattern: none (tests). Red when the fake or `TasksCalls` breaks a rule, or when the rules stop noticing.
#![cfg(all(feature = "conformance", feature = "generated"))]

mod support;

use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_kernel_interfaces::module::Context;
use fs_kernel_mcp::conformance::calls::{ConformanceFixture, run_conformance};
use fs_kernel_mcp::fake::{FAKE_TOOLS, FakeCallsFixture};
use fs_kernel_mcp::serve::{BotSeat, Calls, PersonSeat, TasksCalls};

#[test]
fn the_fake_passes_every_rule_except_the_named_skips() {
    let report = run_conformance(&FakeCallsFixture::default());
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 100,
        "only {} checks ran",
        report.checked()
    );
    let skipped: Vec<_> = report.skipped().iter().map(ToString::to_string).collect();
    assert_eq!(skipped.len(), 1, "skipped: {skipped:#?}");
    assert!(
        skipped
            .iter()
            .all(|s| s.contains("not part of the contract")),
        "{skipped:#?}"
    );
    assert!(!report.is_complete(), "a named skip is never complete");
}

/// The commands of `tasks.capnp` against the fake program of the server tests.
struct TasksFixture;

impl ConformanceFixture for TasksFixture {
    fn calls(&self) -> Box<dyn Calls> {
        Box::new(TasksCalls::new(
            support::serve::client().0,
            support::serve::bot_seat(),
        ))
    }
    fn compose(&self, seat: &Context) -> Option<Result<Box<dyn Calls>, PersonSeat>> {
        Some(BotSeat::of(seat).map(|bot| {
            Box::new(TasksCalls::new(support::serve::client().0, bot)) as Box<dyn Calls>
        }))
    }
    fn declared(&self) -> Vec<ToolSpec> {
        fs_kernel_mcp::tasks_mcp::TOOLS.to_vec()
    }
}

#[test]
fn tasks_calls_pass_what_they_can() {
    let report = run_conformance(&TasksFixture);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 500,
        "only {} checks ran",
        report.checked()
    );
    assert!(
        report
            .skipped()
            .iter()
            .any(|s| s.contains("has no sensitive tool"))
    );
    assert!(!report.is_complete());
}

/// Offers the calls and the tools only: every optional hook says "cannot".
struct Bare;

impl ConformanceFixture for Bare {
    fn calls(&self) -> Box<dyn Calls> {
        FakeCallsFixture::default().calls()
    }
    fn declared(&self) -> Vec<ToolSpec> {
        FAKE_TOOLS.to_vec()
    }
}

#[test]
fn a_fixture_without_the_optional_hooks_is_skipped_never_passed() {
    let report = run_conformance(&Bare);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    for part in ["offers none", "no sensitive tool", "cannot compose"] {
        assert!(
            report.skipped().iter().any(|s| s.contains(part)),
            "no skip names {part}: {:#?}",
            report.skipped()
        );
    }
    assert!(!report.is_complete());
}

/// A fixture that declares nothing: that is a failure, never a pass.
struct Nothing;

impl ConformanceFixture for Nothing {
    fn calls(&self) -> Box<dyn Calls> {
        FakeCallsFixture::default().calls()
    }
    fn declared(&self) -> Vec<ToolSpec> {
        Vec::new()
    }
}

#[test]
fn a_fixture_that_declares_no_tool_fails() {
    let report = run_conformance(&Nothing);
    assert!(
        report.failed("calls: the fixture declares a tool"),
        "{:#?}",
        report.failures()
    );
}
