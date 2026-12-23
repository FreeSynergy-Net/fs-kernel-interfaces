//! The stream of one turn.
//!
//! Pattern: Iterator (async, hand-rolled: one `next`, no `futures` dependency; `async-trait` as in fs-kernel-storage).
//! Dropping the stream CANCELS the provider request: the adapter must stop sending and reading, and the budget counts only what
//! arrived. A stream ends with exactly ONE `Stop` event or exactly ONE `TransportRefusal` (a silent close is a refusal of kind
//! `StreamBroken`), and then returns `None`.

use async_trait::async_trait;

use crate::event::TurnEvent;
use crate::stop::TransportRefusal;

/// Pattern: Iterator - the events of one turn, in order. The request to the provider is made on the FIRST `next` (lazy), so a
/// stream that is dropped unpolled sends nothing.
#[async_trait]
pub trait TurnStream: Send {
    /// The next event; `None` after the stream ended.
    async fn next(&mut self) -> Option<Result<TurnEvent, TransportRefusal>>;
}
