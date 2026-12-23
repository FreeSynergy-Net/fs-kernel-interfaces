//! Rules 1 to 3: the stream, its end, its cancel, its marks.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport under test).

use std::time::Duration;

use super::fixture::{Part, Report, TransportFixture};
use super::kit_data::{actor, euro, run as run_mark};
use super::support::{drain, events, local, plain_ask, stops, text};
use crate::{
    AccountCap, EventBody, RetryAdvice, StopReason, Tokens, TransportKind, TransportRefusal, Usage,
};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    order_and_one_stop(report, fixture).await;
    typed_error_ends(report, fixture).await;
    spend_cap_not_retried(report, fixture).await;
    drop_cancels(report, fixture).await;
    marks(report, fixture).await;
}

async fn order_and_one_stop(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 1: a turn streams text in order and ends with exactly one stop";
    let parts = vec![text("a"), text("b"), text("c"), Part::Stop(StopReason::End)];
    let (transport, _) = local(fixture, parts);
    let mut stream = transport.turn(&plain_ask());
    let items = drain(stream.as_mut()).await;
    let texts: Vec<&str> = events(&items)
        .into_iter()
        .filter_map(|e| match e.body() {
            EventBody::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    report.ensure(texts == ["a", "b", "c"], rule);
    let last_is_stop =
        matches!(items.last(), Some(Ok(e)) if matches!(e.body(), EventBody::Stop(_)));
    report.ensure(stops(&items).len() == 1 && last_is_stop, rule);
    report.ensure(stream.next().await.is_none(), rule);
}

async fn typed_error_ends(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 1b: a stream ends with exactly one stop OR exactly one typed error; a silent close is a typed error";
    let limited = TransportRefusal::new(TransportKind::RateLimited)
        .with_retry(RetryAdvice::After(Duration::from_secs(5)));
    for (parts, kind) in [
        (
            vec![text("a"), Part::Fail(limited)],
            TransportKind::RateLimited,
        ),
        (vec![text("a"), Part::Close], TransportKind::StreamBroken),
    ] {
        let (transport, _) = local(fixture, parts);
        let mut stream = transport.turn(&plain_ask());
        let items = drain(stream.as_mut()).await;
        let errors: Vec<&TransportRefusal> =
            items.iter().filter_map(|i| i.as_ref().err()).collect();
        report.ensure(errors.len() == 1 && errors[0].kind() == kind, rule);
        report.ensure(
            matches!(items.last(), Some(Err(_))) && stops(&items).is_empty(),
            rule,
        );
    }
}

async fn spend_cap_not_retried(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 1c: a spend-cap refusal says Never and is not retried";
    let cap = TransportRefusal::new(TransportKind::SpendCapReached)
        .with_retry(RetryAdvice::After(Duration::from_secs(10)));
    let (transport, _) = local(fixture, vec![Part::Fail(cap)]);
    let mut stream = transport.turn(&plain_ask());
    let items = drain(stream.as_mut()).await;
    let advice = items
        .iter()
        .find_map(|i| i.as_ref().err())
        .map(TransportRefusal::retry);
    report.ensure(advice.is_some_and(|a| !a.may_retry()), rule);
    report.ensure(transport.observed().attempts == 1, rule);
}

async fn drop_cancels(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 2: dropping the stream cancels; nothing more is sent; the budget counts only what arrived";
    let call = |id: &str| {
        Part::ToolCall(
            id.to_owned(),
            super::kit_data::key("files.read"),
            vec![("path".to_owned(), "x".to_owned())],
        )
    };
    let (transport, _) = local(
        fixture,
        vec![
            call("call-1"),
            call("call-2"),
            text("late"),
            Part::Stop(StopReason::ToolUse),
        ],
    );
    let Some(pool) = AccountCap::new(euro("1")) else {
        report.fail(rule, Some("no pool"));
        return;
    };
    let ask = plain_ask().with_account_cap(pool.clone());
    let mut stream = transport.turn(&ask);
    let first = stream.next().await;
    drop(stream);
    let seen = transport.observed();
    report.ensure(matches!(first, Some(Ok(_))), rule);
    report.ensure(seen.cancelled && !seen.continued, rule);
    report.ensure(seen.delivered == 1, rule);
    let held = crate::reservation_amount(&ask).ok();
    let kept = held
        .as_ref()
        .is_some_and(|h| pool.used().compare(h).is_ok_and(std::cmp::Ordering::is_eq));
    report.ensure(kept, rule);
}

async fn marks(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 3: every event carries the ask's actor and run";
    let usage = Usage::Reported(Tokens::none().with_input(1).with_output(1));
    let parts = vec![
        text("a"),
        Part::UsageFinal(usage),
        Part::Stop(StopReason::End),
    ];
    let (transport, _) = local(fixture, parts);
    let mut stream = transport.turn(&plain_ask());
    let items = drain(stream.as_mut()).await;
    let all = events(&items);
    report.ensure(!all.is_empty(), rule);
    report.ensure(
        all.iter()
            .all(|e| e.actor() == &actor() && e.run() == &run_mark()),
        rule,
    );
}
