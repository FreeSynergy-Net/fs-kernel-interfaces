//! Folds the events of one turn into what a host may act on.
//!
//! Pattern: Accumulator. Tool calls are PROVISIONAL until the turn's `Stop`: a complete tool block can still be followed by a
//! refusal. `Round::calls` is empty unless the stop says `ToolUse` (fail closed); a host decides, proposes or runs nothing before.

use crate::codes::ToolRefusal;
use crate::event::{EventBody, TurnEvent};
use crate::provider_text::ProviderText;
use crate::stop::StopReason;
use crate::text::Text;
use crate::thinking::Thinking;
use crate::tool::{ToolCall, ToolResult};

/// Pattern: Accumulator - collects the events of one turn.
#[derive(Debug, Default)]
pub struct TurnCollector {
    text: String,
    thinking: Vec<Thinking>,
    calls: Vec<ToolCall>,
    rejected: Vec<ToolResult>,
    stop: Option<StopReason>,
}

/// Pattern: Value Object - what one finished turn gave.
#[derive(Debug)]
pub struct Round {
    text: Text,
    thinking: Vec<Thinking>,
    calls: Vec<ToolCall>,
    rejected: Vec<ToolResult>,
    stop: Option<StopReason>,
}

impl TurnCollector {
    /// An empty collector.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Take one event of the turn.
    pub fn push(&mut self, event: &TurnEvent) {
        match event.body() {
            EventBody::Text(t) => self.text.push_str(t.as_str()),
            EventBody::Thinking(t) => self.thinking.push(t.clone()),
            EventBody::ToolCall(c) => self.calls.push(c.clone()),
            EventBody::ToolCallRejected { call, reason } => {
                self.rejected.push(ToolResult::refused(
                    call.clone(),
                    *reason,
                    ProviderText::new("The tool call could not be read and was refused."),
                ));
            }
            EventBody::Stop(stop) => self.stop = Some(stop.clone()),
            _ => {}
        }
    }

    /// The turn as it ended.
    #[must_use]
    pub fn finish(self) -> Round {
        Round {
            text: Text::new(&self.text),
            thinking: self.thinking,
            calls: self.calls,
            rejected: self.rejected,
            stop: self.stop,
        }
    }
}

impl Round {
    /// The answer text.
    #[must_use]
    pub fn text(&self) -> &Text {
        &self.text
    }

    /// The thinking blocks (the session keeps them with the assistant turn).
    #[must_use]
    pub fn thinking(&self) -> &[Thinking] {
        &self.thinking
    }

    /// How the turn ended; `None` = it did not (no stop was seen).
    #[must_use]
    pub fn stop(&self) -> Option<&StopReason> {
        self.stop.as_ref()
    }

    /// The calls a host may now decide: only after a `Stop` of `ToolUse`; otherwise none.
    #[must_use]
    pub fn calls(&self) -> &[ToolCall] {
        if self
            .stop
            .as_ref()
            .is_some_and(StopReason::tool_calls_may_run)
        {
            &self.calls
        } else {
            &[]
        }
    }

    /// The refusals for calls the adapter could not read (same call ids); to be sent back with the results, only after `ToolUse`.
    #[must_use]
    pub fn rejected(&self) -> &[ToolResult] {
        if self
            .stop
            .as_ref()
            .is_some_and(StopReason::tool_calls_may_run)
        {
            &self.rejected
        } else {
            &[]
        }
    }

    /// Reason code for a failure: kept for symmetry with the gate's refusals.
    #[must_use]
    pub fn unread_reason() -> ToolRefusal {
        ToolRefusal::BadValue
    }
}
