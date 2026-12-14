//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the provider under test).

use super::cx::Cx;
use super::{ConformanceFixture, rules_quantity, rules_read, rules_write};
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the provider.
pub async fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::new(fixture);
    rules_read::rules(&mut cx).await;
    rules_write::rules(&mut cx).await;
    rules_quantity::rules(&mut cx).await;
    cx.report
}
