//! One turn asked of a model.
//!
//! Pattern: Builder + Value Object. The raw messages and tool results are PRIVATE: an adapter reads them only through
//! `messages_for` and `results_for`, which hold the rules (thinking only back to its own provider and model; a result of a
//! not-for-remote kind never to a remote provider). Actor and run are the ask's and come back on every event.

use std::sync::Arc;

use fs_kernel_interfaces::module::RunMark;
use fs_kernel_types::CommandKey;

use crate::actor::AiActor;
use crate::budget::TurnBudget;
use crate::codes::ToolRefusal;
use crate::model::ModelEntry;
use crate::names::TurnId;
use crate::pool::AccountCap;
use crate::provider::ProviderKey;
use crate::provider_text::ProviderText;
use crate::remote::{RemoteSafety, may_hand_over};
use crate::text::Text;
use crate::thinking::Thinking;
use crate::tool::{ToolCall, ToolOutcome, ToolResult};
use crate::tool_names::ToolNames;

/// Who spoke a message.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The person (or a workflow acting for them).
    User,
    /// The model.
    Assistant,
}

/// Pattern: Value Object - one message of the conversation. An assistant message keeps its thinking blocks and tool calls, so the
/// provider can match results and replay what it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnMessage {
    role: Role,
    text: Text,
    thinking: Vec<Thinking>,
    calls: Vec<ToolCall>,
}

impl TurnMessage {
    /// A message of `role` with `text`.
    #[must_use]
    pub fn new(role: Role, text: Text) -> Self {
        Self {
            role,
            text,
            thinking: Vec::new(),
            calls: Vec::new(),
        }
    }

    /// The same message with the thinking blocks of the turn it records.
    #[must_use]
    pub fn with_thinking(mut self, thinking: Vec<Thinking>) -> Self {
        self.thinking = thinking;
        self
    }

    /// The same message with the tool calls of the turn it records.
    #[must_use]
    pub fn with_calls(mut self, calls: Vec<ToolCall>) -> Self {
        self.calls = calls;
        self
    }

    /// Who spoke.
    #[must_use]
    pub fn role(&self) -> Role {
        self.role
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &Text {
        &self.text
    }

    /// The thinking blocks that may go back (see `TurnAsk::messages_for`).
    #[must_use]
    pub fn thinking(&self) -> &[Thinking] {
        &self.thinking
    }

    /// The tool calls of this message.
    #[must_use]
    pub fn calls(&self) -> &[ToolCall] {
        &self.calls
    }
}

/// Pattern: Value Object - everything one turn needs: who asks (actor + run), which model (catalog data), the conversation, the
/// tools offered, the results of the previous turn as ONE group, and the budget.
#[derive(Clone)]
pub struct TurnAsk {
    turn: TurnId,
    actor: AiActor,
    run: RunMark,
    model: ModelEntry,
    budget: TurnBudget,
    messages: Vec<TurnMessage>,
    tools: Option<ToolNames>,
    results: Vec<ToolResult>,
    input_estimate: Option<u64>,
    remote_rule: Option<Arc<dyn RemoteSafety>>,
    pool: Option<Arc<AccountCap>>,
}

impl std::fmt::Debug for TurnAsk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TurnAsk")
            .field("turn", &self.turn)
            .field("model", self.model.name())
            .field("messages", &self.messages.len())
            .finish_non_exhaustive()
    }
}

impl TurnAsk {
    /// An ask of `model` as `actor` in `run`, under `budget`, with no messages yet.
    #[must_use]
    pub fn new(
        turn: TurnId,
        actor: AiActor,
        run: RunMark,
        model: ModelEntry,
        budget: TurnBudget,
    ) -> Self {
        Self {
            turn,
            actor,
            run,
            model,
            budget,
            messages: Vec::new(),
            tools: None,
            results: Vec::new(),
            input_estimate: None,
            remote_rule: None,
            pool: None,
        }
    }

    /// The same ask with one more message.
    #[must_use]
    pub fn with_message(mut self, message: TurnMessage) -> Self {
        self.messages.push(message);
        self
    }

    /// The same ask offering the tools of `names` (checked one-to-one when built).
    #[must_use]
    pub fn with_tools(mut self, names: ToolNames) -> Self {
        self.tools = Some(names);
        self
    }

    /// The same ask carrying the results of the PREVIOUS turn as one group (replaces any group set before).
    #[must_use]
    pub fn with_tool_results(mut self, results: Vec<ToolResult>) -> Self {
        self.results = results;
        self
    }

    /// The same ask with the session's estimate of its input tokens: used only to RESERVE budget, never as usage.
    #[must_use]
    pub fn with_input_estimate(mut self, tokens: u64) -> Self {
        self.input_estimate = Some(tokens);
        self
    }

    /// The same ask under the host's not-for-remote rule. Without one, a remote provider gets no result of any kind (fail closed).
    #[must_use]
    pub fn with_remote_rule(mut self, rule: Arc<dyn RemoteSafety>) -> Self {
        self.remote_rule = Some(rule);
        self
    }

    /// The same ask charging the shared account cap (reserve before, settle after).
    #[must_use]
    pub fn with_account_cap(mut self, pool: Arc<AccountCap>) -> Self {
        self.pool = Some(pool);
        self
    }

    /// The turn id.
    #[must_use]
    pub fn turn(&self) -> &TurnId {
        &self.turn
    }

    /// The AI actor.
    #[must_use]
    pub fn actor(&self) -> &AiActor {
        &self.actor
    }

    /// The run.
    #[must_use]
    pub fn run(&self) -> &RunMark {
        &self.run
    }

    /// The model (catalog data).
    #[must_use]
    pub fn model(&self) -> &ModelEntry {
        &self.model
    }

    /// The effective budget.
    #[must_use]
    pub fn budget(&self) -> &TurnBudget {
        &self.budget
    }

    /// The tools offered.
    #[must_use]
    pub fn tools(&self) -> Option<&ToolNames> {
        self.tools.as_ref()
    }

    /// The session's input estimate, if any.
    #[must_use]
    pub fn input_estimate(&self) -> Option<u64> {
        self.input_estimate
    }

    /// The shared account cap, if any.
    #[must_use]
    pub fn account_cap(&self) -> Option<&Arc<AccountCap>> {
        self.pool.as_ref()
    }

    /// The messages as they may go to `provider`: a thinking block stays only when its token is bound to this provider AND this
    /// model; on a switch it is dropped, never forwarded.
    #[must_use]
    pub fn messages_for(&self, provider: &ProviderKey) -> Vec<TurnMessage> {
        self.messages
            .iter()
            .map(|m| {
                let mut kept = m.clone();
                kept.thinking
                    .retain(|t| t.replay_for(provider, self.model.name()).is_some());
                kept
            })
            .collect()
    }

    /// The results of the previous turn as they may go to `provider`: a `Done` result of a kind that is not remote-safe is replaced
    /// by a refusal when the provider is remote. The ONLY accessor of the results.
    #[must_use]
    pub fn results_for(&self, provider: &ProviderKey) -> Vec<ToolResult> {
        let rule = self.remote_rule.as_deref();
        self.results
            .iter()
            .map(|r| match r.outcome() {
                ToolOutcome::Done(v) if !may_hand_over(provider, v.kind(), rule) => {
                    ToolResult::refused(
                        r.call().clone(),
                        ToolRefusal::NotForRemote,
                        ProviderText::new("The result may not leave this machine."),
                    )
                }
                _ => r.clone(),
            })
            .collect()
    }

    /// Unfiltered results, for the fake's fault only (`conformance` feature).
    #[cfg(feature = "conformance")]
    pub(crate) fn raw_results(&self) -> &[ToolResult] {
        &self.results
    }

    /// Unfiltered messages, for the fake's fault only (`conformance` feature).
    #[cfg(feature = "conformance")]
    pub(crate) fn raw_messages(&self) -> &[TurnMessage] {
        &self.messages
    }

    /// The offered keys, for the gate and the kit.
    #[must_use]
    pub fn offered(&self) -> Vec<CommandKey> {
        self.tools.iter().flat_map(|t| t.keys().cloned()).collect()
    }
}
