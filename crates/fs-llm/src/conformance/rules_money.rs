//! Rules 18 to 20 and 24: a paid model never runs without a money cap, a local one needs none, a half-priced cache is refused.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport under test).

use super::fixture::{Part, Report, TransportFixture};
use super::kit_data::{ask, budget, budget_without_money, euro, model};
use super::support::{drain, local, stops, text};
use crate::{BudgetKind, ModelEntry, ModelName, Price, StopReason};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    priced_without_cap(report, fixture).await;
    unpriced_without_cap(report, fixture).await;
    priced_with_cap(report, fixture).await;
    half_priced_cache(report, fixture).await;
}

fn script() -> Vec<Part> {
    vec![text("a"), Part::Stop(StopReason::End)]
}

async fn priced_without_cap(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 18: a priced model with no money cap from any source stops with Budget(Money) and sends nothing";
    let (transport, _) = local(fixture, script());
    let mut stream = transport.turn(&ask(model("model-a"), budget_without_money()));
    let items = drain(stream.as_mut()).await;
    report.ensure(
        stops(&items) == [StopReason::Budget(BudgetKind::Money)],
        rule,
    );
    report.ensure(transport.observed().requests_sent == 0, rule);
}

async fn unpriced_without_cap(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 19: an unpriced (local) model needs no money cap and runs";
    let unpriced = ModelEntry::new(ModelName::new("model-local").expect("model"), 1000, 500);
    let (transport, _) = local(fixture, script());
    let mut stream = transport.turn(&ask(unpriced, budget_without_money()));
    let items = drain(stream.as_mut()).await;
    report.ensure(stops(&items) == [StopReason::End], rule);
    report.ensure(transport.observed().requests_sent == 1, rule);
}

async fn priced_with_cap(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 20: a priced model under a money cap that its reservation fits runs";
    let (transport, _) = local(fixture, script());
    let mut stream = transport.turn(&ask(model("model-a"), budget()));
    let items = drain(stream.as_mut()).await;
    report.ensure(stops(&items) == [StopReason::End], rule);
    report.ensure(transport.observed().requests_sent == 1, rule);
}

async fn half_priced_cache(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 24: a price with a cache-read rate but no cache-write rate stops with Budget(Money) and sends nothing";
    let half = Price::new(euro("0.000003"), euro("0.000015")).with_cache_read(euro("0.0000003"));
    let entry =
        ModelEntry::new(ModelName::new("model-half").expect("model"), 1000, 500).with_price(half);
    let (transport, _) = local(fixture, script());
    let mut stream = transport.turn(&ask(entry, budget()));
    let items = drain(stream.as_mut()).await;
    report.ensure(
        stops(&items) == [StopReason::Budget(BudgetKind::Money)],
        rule,
    );
    report.ensure(transport.observed().requests_sent == 0, rule);
}
