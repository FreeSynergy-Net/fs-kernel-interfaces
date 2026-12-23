//! The runner: every rule against the transports and the gate of one fixture.
//!
//! Pattern: Template method (a fixed order of rule groups).

use super::fixture::{Report, TransportFixture};
use super::{rules_budget, rules_guard, rules_money, rules_nested, rules_stream, rules_tools};

/// Run ALL rules against the transports and the gate of `fixture`.
pub async fn run_transport_conformance(fixture: &dyn TransportFixture) -> Report {
    let mut report = Report::default();
    rules_stream::run(&mut report, fixture).await;
    rules_tools::run(&mut report, fixture).await;
    rules_guard::run(&mut report, fixture).await;
    rules_budget::run(&mut report, fixture).await;
    rules_money::run(&mut report, fixture).await;
    rules_nested::run(&mut report, fixture).await;
    report
}
