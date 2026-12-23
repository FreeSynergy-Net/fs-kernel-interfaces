//! Helpers of the rules: draining a stream, building scripts and asks.
//!
//! Pattern: Object Mother (shared helpers).

use std::sync::Arc;

use super::fixture::{KitClock, Part, Script, ScriptedTransport, TransportFixture};
use super::kit_data::{ask, budget, clock, model, provider};
use crate::{EventBody, StopReason, TransportRefusal, TurnAsk, TurnEvent, TurnStream, Where};

/// Everything a stream gives until it ends (at most 64 items, so a stream that never ends is a failure, not a hang).
pub(super) async fn drain(stream: &mut dyn TurnStream) -> Vec<Result<TurnEvent, TransportRefusal>> {
    let mut items = Vec::new();
    while items.len() < 64 {
        match stream.next().await {
            Some(item) => items.push(item),
            None => break,
        }
    }
    items
}

pub(super) fn events(items: &[Result<TurnEvent, TransportRefusal>]) -> Vec<&TurnEvent> {
    items.iter().filter_map(|i| i.as_ref().ok()).collect()
}

pub(super) fn stops(items: &[Result<TurnEvent, TransportRefusal>]) -> Vec<StopReason> {
    events(items)
        .into_iter()
        .filter_map(|e| match e.body() {
            EventBody::Stop(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn text(t: &str) -> Part {
    Part::Text(t.to_owned())
}

/// A transport of the provider `name` at `place` playing `parts`.
pub(super) fn playing(
    fixture: &dyn TransportFixture,
    name: &str,
    place: Where,
    parts: Vec<Part>,
) -> (Box<dyn ScriptedTransport>, Arc<KitClock>) {
    let clock = clock();
    let script = Script {
        provider: provider(name, place),
        parts,
        clock: Arc::clone(&clock),
    };
    (fixture.transport(script), clock)
}

/// A local transport playing `parts`.
pub(super) fn local(
    fixture: &dyn TransportFixture,
    parts: Vec<Part>,
) -> (Box<dyn ScriptedTransport>, Arc<KitClock>) {
    playing(fixture, "local-engine", Where::Local, parts)
}

/// The usual ask: a priced model, the budget of the rows.
pub(super) fn plain_ask() -> TurnAsk {
    ask(model("model-a"), budget())
}
