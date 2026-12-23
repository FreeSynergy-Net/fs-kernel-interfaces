//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the calls under test).

use super::{ConformanceFixture, gate, rules};
use crate::conformance::cx::Cx;
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the calls of the fixture.
pub fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::default();
    rules::declared(&mut cx, fixture);
    rules::undeclared(&mut cx, fixture);
    rules::malformed(&mut cx, fixture);
    gate::no_key_no_call(&mut cx, fixture);
    gate::seat(&mut cx, fixture);
    super::sensitive::sensitive(&mut cx, fixture);
    cx.into_report()
}
