//! The one way any part of FreeSynergy talks to a language model.
//!
//! Pattern: Port (Ports and Adapters). No method of the port takes a gate verdict: the only thing that goes back to the model is
//! the group of `ToolResult`s inside the `TurnAsk` (test `surface`). No provider is part of the contract.

use fs_kernel_types::CommandKey;
use fs_kernel_types::coded::Coded;

use crate::ask::TurnAsk;
use crate::codes::LlmCode;
use crate::names::TurnId;
use crate::provider::ProviderKey;
use crate::stream::TurnStream;
use crate::tool_names::{ToolNames, default_wire_rule};
use crate::usage::{CacheLife, Usage};

/// Pattern: Port - sends one turn to one provider. An adapter maps provider errors to `TransportRefusal`, never panics, holds the
/// key only as a vault reference it resolves inside itself, and builds every event through `TurnEvent::of`.
pub trait ModelTransport: Send + Sync {
    /// Which provider this is (data).
    fn provider(&self) -> &ProviderKey;

    /// Send one turn; the answer streams. Dropping the stream cancels the request. An adapter wraps its raw stream with
    /// `Metered::open` so the budget holds, and sends `ask.results_for(provider)` and `ask.messages_for(provider)` only.
    fn turn(&self, ask: &TurnAsk) -> Box<dyn TurnStream>;

    /// What the provider reported about usage of the turn `turn`; `Unknown` when it did not say (never estimated).
    fn usage(&self, turn: &TurnId) -> Usage;

    /// How long a written cache stays warm for this ask (provider data); `Unknown` when not said.
    fn cache_life(&self, ask: &TurnAsk) -> CacheLife;

    /// The one-to-one map of `keys` to this provider's tool names: an adapter duty. A collision is refused, never overwritten.
    ///
    /// # Errors
    /// `tool-name-collision`.
    fn tool_names(&self, keys: &[CommandKey]) -> Result<ToolNames, Coded<LlmCode>> {
        ToolNames::build(keys, &default_wire_rule)
    }
}
