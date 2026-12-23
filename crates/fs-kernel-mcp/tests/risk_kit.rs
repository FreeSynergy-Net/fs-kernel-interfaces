//! The conformance rules of `RiskSource` against the fake, `MarkFiles` (the one real implementor) and fixtures that offer less.
//!
//! Pattern: none (tests). Red when the fake or `MarkFiles` breaks a rule, or when the rules stop noticing.
#![cfg(feature = "conformance")]

use fs_kernel_mcp::conformance::risk::{ConformanceFixture, run_conformance};
use fs_kernel_mcp::fake::FakeRiskFixture;
use fs_kernel_mcp::{MarkFiles, RiskSource};

#[test]
fn the_fake_passes_every_rule_except_the_named_skip() {
    let report = run_conformance(&FakeRiskFixture);
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 500,
        "only {} checks ran",
        report.checked()
    );
    let skipped: Vec<_> = report.skipped().iter().map(ToString::to_string).collect();
    assert_eq!(skipped.len(), 1, "skipped: {skipped:#?}");
    assert!(
        skipped[0].contains("not part of the contract"),
        "{skipped:#?}"
    );
    assert!(!report.is_complete(), "a named skip is never complete");
}

const MARKS: &str = r#"
[Items]
get = "read"
list = { risk = "read", capability = "item.list" }
create = "add"
edit = "change"
delete = "destructive"
send = "acts-in-name"
claim = { risk = "excluded", reason = "admin" }
[Roles]
"@interface" = { risk = "excluded", reason = "admin" }
[release]
"Items.key" = "a label key, not key material"
[format]
"Items.notes" = "markdown"
[[tool_release]]
tool = "Items.get"
reason = "a false alarm"
source = "tasks.capnp:1"
paths = ["tasks/Items.text"]
"#;

/// `MarkFiles`, built from text (no file is needed).
struct MarkFilesFixture;

impl ConformanceFixture for MarkFilesFixture {
    fn marked(&self) -> Box<dyn RiskSource> {
        Box::new(MarkFiles::from_sources(&[("tasks", MARKS)]).expect("marks"))
    }
    fn empty(&self) -> Box<dyn RiskSource> {
        Box::new(MarkFiles::default())
    }
}

#[test]
fn mark_files_pass_what_they_can() {
    let report = run_conformance(&MarkFilesFixture);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 500,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().iter().any(|s| s.contains("cannot answer")));
}

/// Offers nothing marked at all: the near misses of a low mark are skipped, never passed.
struct Hollow;

impl ConformanceFixture for Hollow {
    fn marked(&self) -> Box<dyn RiskSource> {
        Box::new(
            MarkFiles::from_sources(&[("tasks", "[Items]\ndelete = \"destructive\"\n")])
                .expect("marks"),
        )
    }
    fn empty(&self) -> Box<dyn RiskSource> {
        Box::new(MarkFiles::default())
    }
}

#[test]
fn without_a_low_target_the_near_misses_are_skipped_never_passed() {
    let report = run_conformance(&Hollow);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report
            .skipped()
            .iter()
            .any(|s| s.contains("no target with a low class"))
    );
    assert!(!report.is_complete());
}

#[test]
fn a_second_run_passes_too() {
    let (first, again) = (
        run_conformance(&FakeRiskFixture),
        run_conformance(&FakeRiskFixture),
    );
    assert!(first.failures().is_empty() && again.failures().is_empty());
    assert_eq!(first.checked(), again.checked());
}
