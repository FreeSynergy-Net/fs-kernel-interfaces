//! Rules 5, 11 to 17: the budget holds: limits stop the turn, the reservation fits or not, settles with reported usage or at the
//! reservation, concurrent reservations cannot both fit, a currency mismatch is refused.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport under test).

use std::sync::Arc;
use std::time::Duration;

use super::fixture::{Part, Report, TransportFixture};
use super::kit_data::{ask, budget, euro, key, model};
use super::support::{drain, events, local, plain_ask, stops, text};
use crate::{
    AccountCap, BudgetCaps, BudgetKind, CachedInInput, EventBody, ModelEntry, ModelName, Price,
    StopReason, Tokens, TurnAsk, TurnBudget, Usage, reservation_amount, settled_cost,
};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    limits(report, fixture).await;
    settlement(report, fixture).await;
    cancelled(report, fixture).await;
    does_not_fit(report, fixture).await;
    concurrent(report, fixture).await;
    currency(report, fixture).await;
}

fn call(id: &str) -> Part {
    Part::ToolCall(
        id.to_owned(),
        key("files.read"),
        vec![("path".to_owned(), "x".to_owned())],
    )
}

fn usage(cache: CachedInInput) -> Usage {
    Usage::Reported(
        Tokens::none()
            .with_input(100)
            .with_output(50)
            .with_cache(0, 0, cache),
    )
}

fn pooled(cap: &str) -> (TurnAsk, Arc<AccountCap>) {
    let pool = AccountCap::new(euro(cap)).expect("a money cap");
    (plain_ask().with_account_cap(Arc::clone(&pool)), pool)
}

fn same(a: &fs_kernel_types::Measure, b: &fs_kernel_types::Measure) -> bool {
    a.compare(b).is_ok_and(std::cmp::Ordering::is_eq)
}

async fn limits(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 5: over the budget is StopReason::Budget, never a silent cut";
    let (transport, _) = local(
        fixture,
        vec![
            call("c1"),
            call("c2"),
            call("c3"),
            Part::Stop(StopReason::ToolUse),
        ],
    );
    let mut stream = transport.turn(&plain_ask());
    let items = drain(stream.as_mut()).await;
    let delivered = events(&items)
        .iter()
        .filter(|e| matches!(e.body(), EventBody::ToolCall(_)))
        .count();
    report.ensure(
        delivered == 2 && stops(&items) == [StopReason::Budget(BudgetKind::ToolCalls)],
        rule,
    );
    let loud = Usage::Reported(Tokens::none().with_input(1).with_output(999).with_cache(
        0,
        0,
        CachedInInput::Excluded,
    ));
    let (transport, _) = local(
        fixture,
        vec![
            text("a"),
            Part::UsageFinal(loud),
            Part::Stop(StopReason::End),
        ],
    );
    let mut stream = transport.turn(&plain_ask());
    report.ensure(
        stops(&drain(stream.as_mut()).await) == [StopReason::Budget(BudgetKind::OutputTokens)],
        rule,
    );
    let (transport, clock) = local(
        fixture,
        vec![text("a"), text("b"), Part::Stop(StopReason::End)],
    );
    let mut stream = transport.turn(&plain_ask());
    let _ = stream.next().await;
    clock.advance(Duration::from_secs(61));
    report.ensure(
        stops(&drain(stream.as_mut()).await) == [StopReason::Budget(BudgetKind::WallTime)],
        rule,
    );
}

async fn settlement(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule =
        "row 11: the reservation is held while streaming and settles with the reported usage";
    let (ask, pool) = pooled("1");
    let held = reservation_amount(&ask).expect("a reservation");
    let price: Price = ask.model().price().expect("price").clone();
    let actual = settled_cost(&price, &usage(CachedInInput::Excluded)).expect("a cost");
    let parts = vec![
        text("a"),
        Part::UsageFinal(usage(CachedInInput::Excluded)),
        Part::Stop(StopReason::End),
    ];
    let (transport, _) = local(fixture, parts);
    let mut stream = transport.turn(&ask);
    let _ = stream.next().await;
    report.ensure(same(&pool.used(), &held), rule);
    let _ = drain(stream.as_mut()).await;
    report.ensure(same(&pool.used(), &actual), rule);
    let rule =
        "row 12: usage missing, or a cache count that is unclear, settles AT THE RESERVATION";
    for final_usage in [None, Some(usage(CachedInInput::Unknown))] {
        let (ask, pool) = pooled("1");
        let held = reservation_amount(&ask).expect("a reservation");
        let mut parts = vec![text("a")];
        parts.extend(final_usage.map(Part::UsageFinal));
        parts.push(Part::Stop(StopReason::End));
        let (transport, _) = local(fixture, parts);
        let mut stream = transport.turn(&ask);
        let _ = drain(stream.as_mut()).await;
        drop(stream);
        report.ensure(same(&pool.used(), &held), rule);
    }
}

async fn cancelled(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule =
        "row 12b: a cancelled stream settles at the reservation unless the final usage arrived";
    for (with_final, expect_actual) in [(false, false), (true, true)] {
        let (ask, pool) = pooled("1");
        let held = reservation_amount(&ask).expect("a reservation");
        let price: Price = ask.model().price().expect("price").clone();
        let actual = settled_cost(&price, &usage(CachedInInput::Excluded)).expect("a cost");
        let mut parts = vec![text("a")];
        if with_final {
            parts.push(Part::UsageFinal(usage(CachedInInput::Excluded)));
        }
        parts.push(Part::Stop(StopReason::End));
        let (transport, _) = local(fixture, parts);
        let mut stream = transport.turn(&ask);
        for _ in 0..=usize::from(with_final) {
            let _ = stream.next().await;
        }
        drop(stream);
        let want = if expect_actual { &actual } else { &held };
        report.ensure(same(&pool.used(), want), rule);
    }
}

async fn does_not_fit(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 15: a reservation that does not fit the cap stops the turn with Budget and sends nothing";
    let (ask, pool) = pooled("0.001");
    let (transport, _) = local(fixture, vec![text("a"), Part::Stop(StopReason::End)]);
    let mut stream = transport.turn(&ask);
    let items = drain(stream.as_mut()).await;
    report.ensure(
        stops(&items) == [StopReason::Budget(BudgetKind::Money)],
        rule,
    );
    report.ensure(
        transport.observed().requests_sent == 0 && pool.used().value.is_zero(),
        rule,
    );
}

async fn concurrent(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 16: two turns at once cannot both fit into the remainder of a shared cap";
    let pool = AccountCap::new(euro("0.005")).expect("a money cap");
    let (a, _) = local(fixture, vec![text("a"), Part::Stop(StopReason::End)]);
    let (b, _) = local(fixture, vec![text("b"), Part::Stop(StopReason::End)]);
    let ask = plain_ask().with_account_cap(Arc::clone(&pool));
    let (mut first, mut second) = std::thread::scope(|scope| {
        let x = scope.spawn(|| a.turn(&ask));
        let y = scope.spawn(|| b.turn(&ask));
        (x.join().expect("thread"), y.join().expect("thread"))
    });
    let refused = [drain(first.as_mut()).await, drain(second.as_mut()).await]
        .iter()
        .filter(|items| stops(items) == [StopReason::Budget(BudgetKind::Money)])
        .count();
    report.ensure(refused == 1, rule);
}

async fn currency(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 17: a price in another currency than the cap is refused, never converted";
    let dollar =
        |amount: &str| fs_kernel_types::Measure::from_parts(amount, "iso4217:USD").expect("dollar");
    let priced = ModelEntry::new(ModelName::new("model-usd").expect("m"), 1000, 500)
        .with_price(Price::new(dollar("0.000003"), dollar("0.000015")));
    let (transport, _) = local(fixture, vec![text("a"), Part::Stop(StopReason::End)]);
    let bounded: TurnBudget = budget();
    let mut stream = transport
        .turn(&ask(priced, bounded).with_account_cap(AccountCap::new(euro("1")).expect("cap")));
    report.ensure(
        stops(&drain(stream.as_mut()).await) == [StopReason::Budget(BudgetKind::Money)],
        rule,
    );
    let mixed = TurnBudget::effective(
        &BudgetCaps::none().with_money(euro("1")),
        &BudgetCaps::none().with_money(dollar("1")),
        &BudgetCaps::none(),
    );
    report.ensure(mixed.is_err(), rule);
    let _ = model("unused");
}
