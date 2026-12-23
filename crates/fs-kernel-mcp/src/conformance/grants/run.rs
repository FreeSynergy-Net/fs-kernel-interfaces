//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the grants under test).

use super::{ConformanceFixture, names, rules};
use crate::conformance::cx::Cx;
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the grants of the fixture.
pub fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::default();
    rules::nothing_by_default(&mut cx, fixture);
    names::no_empty_names(&mut cx);
    rules::exact_grant(&mut cx, fixture);
    names::exact_places(&mut cx, fixture);
    rules::held_by_its_object(&mut cx, fixture);
    rules::door(&mut cx, fixture);
    rules::revocation(&mut cx, fixture);
    cx.into_report()
}
