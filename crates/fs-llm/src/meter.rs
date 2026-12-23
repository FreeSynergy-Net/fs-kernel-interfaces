//! The budget holds while a turn streams: reserve before, count what arrives, settle after.
//!
//! Pattern: Decorator (around a raw `TurnStream`) + Reservation. Before the request: the reservation (the input estimate at the
//! DEAREST rate plus the max output tokens, in `Measure`) must fit the turn's money cap and the shared account cap, else the only
//! event is `Stop(Budget(Money))` and nothing is sent. A PRICED model with NO money cap from any source (account, settings, permit
//! profile, shared account cap) is refused the same way (a paid model never runs without a bound); an UNPRICED (local) model needs
//! none. Wall time is checked only at poll boundaries (before each `next`), so the host's timeout is the hard bound. While streaming: tool calls, output tokens and wall time are counted from what
//! ARRIVED. After: settled with the final reported usage; with no final usage, an unclear cache count or a missing price it settles
//! AT THE RESERVATION (over-counts, never under). Dropping the stream cancels the request and settles the same way.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_types::{Decimal, Measure, Monotonic};

use crate::ask::TurnAsk;
use crate::event::{EventBody, TurnEvent};
use crate::model::Price;
use crate::pool::{BudgetRefusal, Reservation};
use crate::stop::{BudgetKind, StopReason, TransportKind, TransportRefusal};
use crate::stream::TurnStream;
use crate::usage::{CachedInInput, Usage};

fn times(rate: &Measure, tokens: u64) -> Result<Measure, BudgetRefusal> {
    let count = i64::try_from(tokens).map_err(|_| BudgetRefusal::Arithmetic)?;
    rate.scaled(&Decimal::from_i64(count))
        .map_err(|_| BudgetRefusal::Arithmetic)
}

fn sum(
    parts: impl IntoIterator<Item = Result<Measure, BudgetRefusal>>,
) -> Result<Measure, BudgetRefusal> {
    let mut total: Option<Measure> = None;
    for part in parts {
        let part = part?;
        total = Some(match total {
            None => part,
            Some(have) => have
                .checked_add(&part)
                .map_err(|_| BudgetRefusal::CurrencyMismatch)?,
        });
    }
    total.ok_or(BudgetRefusal::PriceMissing)
}

/// The dearest of the rates that can apply to an input token (input, cache write, cache read).
///
/// A price that names a cache READ rate but no cache WRITE rate is half-priced: a provider that caches may bill the write above
/// every rate named, so a reservation could under-reserve. That is `PriceMissing` (the turn stops before sending, fail closed).
/// A price with no cache rate at all says the model bills no cache separately.
fn dearest(price: &Price) -> Result<&Measure, BudgetRefusal> {
    if price.cache_read_token().is_some() != price.cache_write_token().is_some() {
        return Err(BudgetRefusal::PriceMissing);
    }
    let mut best = price.input_token();
    for rate in [price.cache_write_token(), price.cache_read_token()]
        .into_iter()
        .flatten()
    {
        if best
            .compare(rate)
            .map_err(|_| BudgetRefusal::CurrencyMismatch)?
            == std::cmp::Ordering::Less
        {
            best = rate;
        }
    }
    if !best.is_money() {
        return Err(BudgetRefusal::CurrencyMismatch);
    }
    Ok(best)
}

/// The money to hold before the turn: the input estimate (the model's context size when the session gave none) at the dearest rate,
/// plus the largest output (the smaller of the budget and the model) at the output rate.
///
/// # Errors
/// `PriceMissing`, `CurrencyMismatch`, `Arithmetic`.
pub fn reservation_amount(ask: &TurnAsk) -> Result<Measure, BudgetRefusal> {
    let price = ask.model().price().ok_or(BudgetRefusal::PriceMissing)?;
    let input = ask.input_estimate().unwrap_or(ask.model().context_tokens());
    let output = ask
        .budget()
        .max_output_tokens()
        .min(ask.model().max_output_tokens());
    sum([
        times(dearest(price)?, input),
        times(price.output_token(), output),
    ])
}

/// The cost of a turn from its final usage; `None` = it cannot be told (a count missing, the cache count unclear, a rate missing):
/// the caller settles at the reservation.
#[must_use]
pub fn settled_cost(price: &Price, usage: &Usage) -> Option<Measure> {
    let t = usage.reported()?;
    let (input, output) = (t.input()?, t.output()?);
    let (read, write) = (t.cache_read()?, t.cache_write()?);
    let billed_input = match t.cached_in_input() {
        CachedInInput::Excluded => input,
        CachedInInput::Included => input.checked_sub(read)?,
        _ => return None,
    };
    let cached = |tokens: u64, rate: Option<&Measure>| match (tokens, rate) {
        (0, _) => Some(Ok(None)),
        (_, Some(rate)) => Some(times(rate, tokens).map(Some)),
        (_, None) => None,
    };
    let mut parts = vec![
        times(price.input_token(), billed_input),
        times(price.output_token(), output),
    ];
    for extra in [
        cached(read, price.cache_read_token())?,
        cached(write, price.cache_write_token())?,
    ] {
        match extra {
            Ok(Some(part)) => parts.push(Ok(part)),
            Ok(None) => {}
            Err(_) => return None,
        }
    }
    sum(parts).ok()
}

struct Refused(Option<TurnEvent>);

#[async_trait]
impl TurnStream for Refused {
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>> {
        self.0.take().map(Ok)
    }
}

/// Pattern: Decorator - a raw stream under the budget of its ask.
pub struct Metered {
    inner: Option<Box<dyn TurnStream>>,
    ask: TurnAsk,
    clock: Arc<dyn Monotonic>,
    started: Duration,
    calls: u64,
    final_usage: Option<Usage>,
    stop_seen: bool,
    ended: bool,
    reserved: Option<Measure>,
    reservation: Option<Reservation>,
}

impl Metered {
    /// Put `inner` under the budget of `ask`. The reservation is made here; when it is refused the stream's only event is
    /// `Stop(Budget(Money))` and `inner` is dropped unpolled (nothing is sent).
    #[must_use]
    pub fn open(
        inner: Box<dyn TurnStream>,
        ask: &TurnAsk,
        clock: Arc<dyn Monotonic>,
    ) -> Box<dyn TurnStream> {
        let refused = || -> Box<dyn TurnStream> {
            let stop = EventBody::Stop(StopReason::Budget(BudgetKind::Money));
            Box::new(Refused(Some(TurnEvent::of(ask, stop))))
        };
        let (mut reserved, mut reservation) = (None, None);
        let capped = ask.budget().money().is_some() || ask.account_cap().is_some();
        if !capped && ask.model().price().is_some() {
            // A PRICED model with no money cap named by any source would spend without bound: stop before sending.
            return refused();
        }
        if capped {
            let Ok(amount) = reservation_amount(ask) else {
                return refused();
            };
            if let Some(cap) = ask.budget().money()
                && amount
                    .compare(cap)
                    .map_or(true, |o| o == std::cmp::Ordering::Greater)
            {
                return refused();
            }
            if let Some(pool) = ask.account_cap() {
                let Ok(held) = pool.reserve(&amount) else {
                    return refused();
                };
                reservation = Some(held);
            }
            reserved = Some(amount);
        }
        let started = clock.elapsed();
        Box::new(Self {
            inner: Some(inner),
            ask: ask.clone(),
            clock,
            started,
            calls: 0,
            final_usage: None,
            stop_seen: false,
            ended: false,
            reserved,
            reservation,
        })
    }

    /// Settle once: the actual cost when the final usage allows, else the reservation. Returns the settled amount.
    fn settle(&mut self) -> Option<Measure> {
        let reserved = self.reserved.take()?;
        let actual = self
            .ask
            .model()
            .price()
            .zip(self.final_usage.as_ref())
            .and_then(|(price, usage)| settled_cost(price, usage))
            .unwrap_or_else(|| reserved.clone());
        if let Some(held) = self.reservation.take() {
            held.settle(&actual);
        }
        Some(actual)
    }

    fn stop(&mut self, kind: BudgetKind) -> TurnEvent {
        self.inner = None;
        self.ended = true;
        self.stop_seen = true;
        TurnEvent::of(&self.ask, EventBody::Stop(StopReason::Budget(kind)))
    }
}

impl Drop for Metered {
    fn drop(&mut self) {
        self.inner = None;
        self.settle();
    }
}

#[async_trait]
impl TurnStream for Metered {
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>> {
        if self.ended {
            return None;
        }
        let spent = self.clock.elapsed().saturating_sub(self.started);
        let wall = self.ask.budget().max_wall();
        if spent > wall || wall.is_zero() {
            return Some(Ok(self.stop(BudgetKind::WallTime)));
        }
        let item = self.inner.as_mut()?.next().await;
        let event = match item {
            Some(Ok(event)) => event,
            Some(Err(refusal)) => {
                self.ended = true;
                return Some(Err(refusal));
            }
            None => {
                self.ended = true;
                return (!self.stop_seen)
                    .then(|| Err(TransportRefusal::new(TransportKind::StreamBroken)));
            }
        };
        match event.body() {
            EventBody::ToolCall(_) => {
                self.calls += 1;
                if self.calls > self.ask.budget().max_tool_calls() {
                    return Some(Ok(self.stop(BudgetKind::ToolCalls)));
                }
            }
            EventBody::Usage(usage) | EventBody::UsageFinal(usage) => {
                let output = usage.reported().and_then(super::usage::Tokens::output);
                if output.is_some_and(|n| n > self.ask.budget().max_output_tokens()) {
                    return Some(Ok(self.stop(BudgetKind::OutputTokens)));
                }
                if matches!(event.body(), EventBody::UsageFinal(_)) {
                    self.final_usage = Some(*usage);
                }
            }
            EventBody::Stop(_) => {
                self.ended = true;
                self.stop_seen = true;
                let actual = self.settle();
                let cap = self.ask.budget().money();
                let over = actual.zip(cap).is_some_and(|(a, c)| {
                    a.compare(c)
                        .map_or(true, |o| o == std::cmp::Ordering::Greater)
                });
                if over {
                    return Some(Ok(TurnEvent::of(
                        &self.ask,
                        EventBody::Stop(StopReason::Budget(BudgetKind::Money)),
                    )));
                }
            }
            _ => {}
        }
        Some(Ok(event))
    }
}
