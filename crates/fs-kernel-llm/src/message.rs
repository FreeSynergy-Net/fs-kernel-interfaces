//! One message of the conversation.
//!
//! Pattern: Value Object. An assistant message keeps its thinking blocks and tool calls, so the provider can match results and
//! replay what it needs. It holds calls but NO results: only the previous group passes `TurnAsk::results_for`.

use crate::names::ModelName;
use crate::provider::ProviderKey;
use crate::text::Text;
use crate::thinking::Thinking;
use crate::tool::ToolCall;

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

    /// Keep only the thinking blocks bound to `provider` and `model`.
    pub(crate) fn keep_thinking_for(&mut self, provider: &ProviderKey, model: &ModelName) {
        self.thinking
            .retain(|t| t.replay_for(provider, model).is_some());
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
