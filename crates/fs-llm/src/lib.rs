//! `fs-kernel-llm`: the language-model contract. How anything in FreeSynergy talks to a language model and what comes back.
//!
//! * The port: [`ModelTransport`] (one `turn` per ask, answered by a [`TurnStream`]; dropping the stream cancels) and
//!   [`ModelCatalogSource`] (the models on offer). No provider is part of the contract: [`ProviderKey`] is data (name + [`Where`]),
//!   and model ids, context sizes, prices and abilities are catalog data ([`ModelEntry`], [`Price`]), never constants.
//! * Actor and run on everything: [`TurnAsk`] and every [`TurnEvent`] carry the [`AiActor`] and the `RunMark` the doors stamp.
//! * Tool calls are typed REQUESTS ([`ToolCall`]: call id, `CommandKey`, the `Invocation` arguments, checked by the doors' record
//!   check in [`check_arguments`]). The order of the gate is on [`ToolGate`]; results go back as [`ToolResult`] (`Done`, `Refused`,
//!   `Proposed`). Calls are provisional until the turn's `Stop` is `ToolUse` ([`Round::calls`]).
//! * Data leaving the machine: [`RemoteSafety`] (fail closed). No secret in any type: a provider key is a vault reference resolved
//!   inside the adapter. Provider text is [`ProviderText`] (bounded, sanitized, never a reason code).
//! * Budget: [`TurnBudget::effective`] (the minimum of three optional caps), [`AccountCap`] and [`Reservation`], [`Metered`].
//!   A PRICED model with no money cap from any source (account, settings, permit profile, shared account cap) stops with
//!   `Stop(Budget(Money))` before anything is sent; an unpriced model runs only when local (cost zero, with or without a cap), a
//!   remote one never (`PriceMissing`). A price with a cache-read rate but no
//!   cache-write rate cannot be reserved (`PriceMissing`, same stop). Wall time is checked only at poll boundaries (before each
//!   `next`), so the HOST'S timeout is the hard bound.
//! * Results to a remote provider: [`TurnAsk::results_for`] asks the not-for-remote rule for EVERY kind inside a [`ToolValue`]
//!   (top kind and all nested parts); one "no" or one unknown kind refuses the whole result.
//! * Feature `conformance`: the rows every transport must pass, a fake transport, the reference gate and the faults.
//!
//! Deliberately not here: sessions, handoff, the chat window, any provider adapter, the real gate, key storage.
//! Dependency edge: this crate depends on fs-kernel-interfaces, never the reverse (test `reverse_edge`).
//!
//! Pattern: Port and Adapter ([`ModelTransport`]) + Value Objects + Chain of Responsibility ([`ToolGate`]). Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod actor;
mod args;
mod ask;
mod budget;
mod codes;
mod collector;
mod cost;
mod event;
mod gate;
mod message;
mod meter;
mod model;
mod names;
mod pool;
mod provider;
mod provider_text;
mod remote;
mod stop;
mod stream;
mod text;
mod thinking;
mod tool;
mod tool_names;
mod transport;
mod usage;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use actor::AiActor;
pub use args::check_arguments;
pub use ask::TurnAsk;
pub use budget::{BudgetCaps, TurnBudget};
pub use codes::{LlmCode, ToolRefusal, keys};
pub use collector::{Round, TurnCollector};
pub use cost::{reservation_amount, settled_cost};
pub use event::{EventBody, TurnEvent};
pub use gate::{Audit, AuditEntry, AuditLine, CallScope, ToolCatalog, ToolGate};
pub use message::{Role, TurnMessage};
pub use meter::Metered;
pub use model::{ModelCatalogSource, ModelEntry, Price};
pub use names::{
    AbilityName, CallId, ModelName, ProposalId, ProviderName, RequestId, TurnId, WireToolName,
};
pub use pool::{AccountCap, BudgetRefusal, Reservation};
pub use provider::{ProviderKey, Where};
pub use provider_text::{PROVIDER_TEXT_MAX, ProviderText};
pub use remote::{RemoteSafety, may_hand_over};
pub use stop::{BudgetKind, RefusalNote, RetryAdvice, StopReason, TransportKind, TransportRefusal};
pub use stream::TurnStream;
pub use text::Text;
pub use thinking::{ReplayToken, Thinking, ThinkingKind};
pub use tool::{ToolCall, ToolOutcome, ToolResult, ToolValue};
pub use tool_names::{ToolNames, default_wire_rule};
pub use transport::ModelTransport;
pub use usage::{CacheLife, CachedInInput, Tokens, Usage};
