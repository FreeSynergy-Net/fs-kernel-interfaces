//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the source under test).

use super::{ConformanceFixture, rules};
use crate::conformance::cx::Cx;
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the risk source of the fixture.
pub fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::default();
    rules::defaults(&mut cx, fixture);
    rules::near_misses(&mut cx, fixture);
    rules::listed_targets(&mut cx, fixture);
    rules::cannot_answer(&mut cx, fixture);
    rules::classes(&mut cx);
    cx.into_report()
}
