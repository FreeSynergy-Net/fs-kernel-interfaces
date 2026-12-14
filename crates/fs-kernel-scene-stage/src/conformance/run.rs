//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the stage under test).

use super::cx::Cx;
use super::{ConformanceFixture, rules_change, rules_report, rules_show};
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the engine.
pub fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::new(fixture);
    rules_show::rules(&mut cx);
    rules_change::rules(&mut cx);
    rules_report::rules(&mut cx);
    cx.report
}
