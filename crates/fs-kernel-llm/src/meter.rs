//! The budget holds while a turn streams: reserve before, count what arrives, settle after.
//!
//! Pattern: Decorator (around a raw `TurnStream`) + Reservation. Before the request: the reservation (the input estimate at the
//! DEAREST rate plus the max output tokens, in `Measure`) must fit the turn's money cap and the shared account cap, else the only
//! event is `Stop(Budget(Money))` and nothing is sent. A PRICED model with NO money cap from any source (account, settings, permit
//! profile, shared account cap) is refused the same way (a paid model never runs without a bound). An UNPRICED model is safe only
//! where it is LOCAL: it costs zero and runs with or without a cap (a zero hold under a cap); an unpriced REMOTE model is refused
//! always (`PriceMissing`: a remote price we lack is unknown, never free). Wall time is checked only at poll boundaries (before each `next`), so the host's timeout is the hard bound. While streaming: tool calls, output tokens and wall time are counted from what
//! ARRIVED. After: settled with the final reported usage; with no final usage, an unclear cache count or a missing price it settles
//! AT THE RESERVATION (over-counts, never under). Dropping the stream cancels the request and settles the same way.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_types::{Decimal, Measure, Monotonic, UnitRef};

use crate::ask::TurnAsk;
use crate::cost::{reservation_amount, settled_cost};
use crate::event::{EventBody, TurnEvent};
use crate::pool::Reservation;
use crate::provider::Where;
use crate::stop::{BudgetKind, StopReason, TransportKind, TransportRefusal};
use crate::stream::TurnStream;
use crate::usage::Usage;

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
    /// Put `inner` under the budget of `ask`, for a provider at `place`. The reservation is made here; when it is refused the
    /// stream's only event is `Stop(Budget(Money))` and `inner` is dropped unpolled (nothing is sent).
    ///
    /// Unpriced is safe only where it is local: an unpriced model at a place that does not stay here is refused (`PriceMissing`,
    /// with or without a cap); an unpriced local model costs zero (a zero reservation under a cap, none without one).
    #[must_use]
    pub fn open(
        inner: Box<dyn TurnStream>,
        ask: &TurnAsk,
        place: Where,
        clock: Arc<dyn Monotonic>,
    ) -> Box<dyn TurnStream> {
        let refused = || -> Box<dyn TurnStream> {
            let stop = EventBody::Stop(StopReason::Budget(BudgetKind::Money));
            Box::new(Refused(Some(TurnEvent::of(ask, stop))))
        };
        let (mut reserved, mut reservation) = (None, None);
        let capped = ask.budget().money().is_some() || ask.account_cap().is_some();
        let priced = ask.model().price().is_some();
        if !priced && !place.stays_here() {
            // A price we lack for a remote model is unknown, never free.
            return refused();
        }
        if !capped && priced {
            // A PRICED model with no money cap named by any source would spend without bound: stop before sending.
            return refused();
        }
        if capped && !priced {
            // Unpriced and local: cost zero. A zero hold in the unit of each cap; the turn cap's unit counts the settlement.
            let zero = |unit: &UnitRef| Measure::new(Decimal::from_i64(0), unit.clone());
            if let Some(pool) = ask.account_cap() {
                let Ok(held) = pool.reserve(&zero(&pool.unit())) else {
                    return refused();
                };
                reservation = Some(held);
            }
            let unit = ask.budget().money().map_or_else(
                || ask.account_cap().map(|pool| pool.unit()),
                |cap| Some(cap.unit.clone()),
            );
            reserved = unit.as_ref().map(zero);
        } else if capped {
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
