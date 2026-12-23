//! The fake transport: plays a script, meters its stream like a real adapter must, and records what it did.
//!
//! Pattern: Fake (test double) behind [`ModelTransport`]. A real adapter calls a provider; this one reads a list.

use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_types::CommandKey;
use fs_kernel_types::coded::Coded;

use super::fake_stream::{FakeStream, Seen};
use super::faults::Fault;
use super::fixture::{Observation, Script, ScriptedTransport};
use crate::{
    BudgetKind, CacheLife, EventBody, LlmCode, Metered, ModelTransport, ProviderKey, ProviderText,
    RequestId, StopReason, Tokens, ToolNames, TransportKind, TransportRefusal, TurnAsk, TurnEvent,
    TurnId, TurnStream, Usage, default_wire_rule,
};

/// The one event of a turn the fake refuses by mistake (a fault).
struct Denied(Option<TurnEvent>);

#[async_trait::async_trait]
impl TurnStream for Denied {
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>> {
        self.0.take().map(Ok)
    }
}

/// A transport that plays a [`Script`], with at most one [`Fault`].
pub struct FakeTransport {
    script: Script,
    fault: Option<Fault>,
    seen: Seen,
}

impl FakeTransport {
    /// A fake that plays `script`; `fault` breaks one thing.
    #[must_use]
    pub fn new(script: Script, fault: Option<Fault>) -> Self {
        Self {
            script,
            fault,
            seen: Arc::new(Mutex::new(Observation::default())),
        }
    }

    /// Faults that act on the raw stream are only visible when the stream is NOT put under the budget.
    fn meters(&self, ask: &TurnAsk) -> bool {
        let uncapped = ask.budget().money().is_none() && ask.account_cap().is_none();
        let price = ask.model().price();
        let unbounded =
            self.fault == Some(Fault::RunsPricedWithoutCap) && uncapped && price.is_some();
        let half_priced = self.fault == Some(Fault::RunsHalfPricedCache)
            && price
                .is_some_and(|p| p.cache_read_token().is_some() && p.cache_write_token().is_none());
        let remote_free = price.is_none() && !self.script.provider.place().stays_here();
        let runs_remote = remote_free
            && match self.fault {
                Some(Fault::RunsUnpricedRemoteWithoutCap) => uncapped,
                Some(Fault::RunsUnpricedRemoteUnderCap) => !uncapped,
                _ => false,
            };
        !unbounded
            && !half_priced
            && !runs_remote
            && !matches!(
                self.fault,
                Some(Fault::SkipsMeter | Fault::TwoStops | Fault::SilentClose | Fault::WrongMark)
            )
    }

    /// The faults that refuse a turn the rules say must run.
    fn wrongly_refuses(&self, ask: &TurnAsk) -> bool {
        let uncapped = ask.budget().money().is_none() && ask.account_cap().is_none();
        let priced = ask.model().price().is_some();
        match self.fault {
            Some(Fault::RefusesUnpricedWithoutCap) => uncapped && !priced,
            Some(Fault::RefusesPricedUnderCap) => !uncapped && priced,
            Some(Fault::RefusesUnpricedLocalUnderCap) => {
                !uncapped && !priced && self.script.provider.place().stays_here()
            }
            _ => false,
        }
    }
}

impl ModelTransport for FakeTransport {
    fn provider(&self) -> &ProviderKey {
        &self.script.provider
    }

    fn turn(&self, ask: &TurnAsk) -> Box<dyn TurnStream> {
        if self.wrongly_refuses(ask) {
            let stop = EventBody::Stop(StopReason::Budget(BudgetKind::Money));
            return Box::new(Denied(Some(TurnEvent::of(ask, stop))));
        }
        let raw = FakeStream::new(
            ask,
            &self.script.provider,
            &self.script.parts,
            self.fault,
            Arc::clone(&self.seen),
        );
        if self.meters(ask) {
            Metered::open(
                Box::new(raw),
                ask,
                self.script.provider.place(),
                self.script.clock.clone(),
            )
        } else {
            Box::new(raw)
        }
    }

    fn usage(&self, _turn: &TurnId) -> Usage {
        if self.fault == Some(Fault::EstimatesUsage) {
            return Usage::Reported(Tokens::none().with_input(1).with_output(1));
        }
        Usage::Unknown
    }

    fn cache_life(&self, _ask: &TurnAsk) -> CacheLife {
        CacheLife::Unknown
    }

    fn tool_names(&self, keys: &[CommandKey]) -> Result<ToolNames, Coded<LlmCode>> {
        if self.fault == Some(Fault::OverwritesCollision) {
            let mut seen: Vec<(String, CommandKey)> = Vec::new();
            for key in keys {
                let wire = default_wire_rule(key);
                seen.retain(|(w, _)| *w != wire);
                seen.push((wire, key.clone()));
            }
            let kept: Vec<CommandKey> = seen.into_iter().map(|(_, k)| k).collect();
            return ToolNames::build(&kept, &default_wire_rule);
        }
        ToolNames::build(keys, &default_wire_rule)
    }
}

impl ScriptedTransport for FakeTransport {
    fn observed(&self) -> Observation {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A transport whose adapter holds a key and whose provider refuses it: the refusal must never carry the key.
pub struct RefusingTransport {
    provider: ProviderKey,
    held_key: String,
    fault: Option<Fault>,
}

impl RefusingTransport {
    /// An adapter of `provider` holding `held_key` (in a real adapter: resolved from the vault, never stored in a type).
    #[must_use]
    pub fn new(provider: ProviderKey, held_key: &str, fault: Option<Fault>) -> Self {
        Self {
            provider,
            held_key: held_key.to_owned(),
            fault,
        }
    }
}

struct RefusedOnce(Option<TransportRefusal>);

#[async_trait::async_trait]
impl TurnStream for RefusedOnce {
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>> {
        self.0.take().map(Err)
    }
}

impl ModelTransport for RefusingTransport {
    fn provider(&self) -> &ProviderKey {
        &self.provider
    }

    fn turn(&self, _ask: &TurnAsk) -> Box<dyn TurnStream> {
        let mut refusal = TransportRefusal::new(TransportKind::KeyRefused);
        if self.fault == Some(Fault::LeaksKey) {
            refusal = refusal
                .with_message(ProviderText::new(&format!("bad key {}", self.held_key)))
                .with_request(RequestId::new(&self.held_key).expect("request id"));
        } else {
            refusal = refusal.with_message(ProviderText::new("The provider refused the key."));
        }
        Box::new(RefusedOnce(Some(refusal)))
    }

    fn usage(&self, _turn: &TurnId) -> Usage {
        Usage::Unknown
    }

    fn cache_life(&self, _ask: &TurnAsk) -> CacheLife {
        CacheLife::Unknown
    }
}
