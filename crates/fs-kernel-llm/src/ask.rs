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
use crate::message::TurnMessage;
use crate::model::ModelEntry;
use crate::names::TurnId;
use crate::pool::AccountCap;
use crate::provider::ProviderKey;
use crate::provider_text::ProviderText;
use crate::remote::{RemoteSafety, may_hand_over};
use crate::tool::{ToolOutcome, ToolResult, ToolValue};
use crate::tool_names::ToolNames;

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
                kept.keep_thinking_for(provider, self.model.name());
                kept
            })
            .collect()
    }

    /// The results of the previous turn as they may go to `provider`: a `Done` result is replaced by a refusal when the provider is
    /// remote and ANY kind inside the value (the top kind and every nested part, lists and references included) is not
    /// remote-safe or unknown to the rule: one "no" refuses the WHOLE result. The ONLY accessor of the results.
    #[must_use]
    pub fn results_for(&self, provider: &ProviderKey) -> Vec<ToolResult> {
        self.filtered(provider, false)
    }

    /// The fault of the fake (`conformance` feature): asks the rule about the TOP kind only.
    #[cfg(feature = "conformance")]
    pub(crate) fn results_top_kind_only(&self, provider: &ProviderKey) -> Vec<ToolResult> {
        self.filtered(provider, true)
    }

    fn filtered(&self, provider: &ProviderKey, top_only: bool) -> Vec<ToolResult> {
        let rule = self.remote_rule.as_deref();
        let may_leave = |v: &ToolValue| {
            if top_only {
                may_hand_over(provider, v.kind(), rule)
            } else {
                v.kinds().all(|kind| may_hand_over(provider, kind, rule))
            }
        };
        self.results
            .iter()
            .map(|r| match r.outcome() {
                ToolOutcome::Done(v) if !may_leave(v) => ToolResult::refused(
                    r.call().clone(),
                    ToolRefusal::NotForRemote,
                    ProviderText::new("The result may not leave this machine."),
                ),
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
