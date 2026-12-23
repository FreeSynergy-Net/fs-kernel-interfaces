//! What leaves a transport: events that all carry the ask's actor and run.
//!
//! Pattern: Value Object (the mark is part of the event: an adapter builds an event ONLY through `TurnEvent::of`, from the ask, so
//! "written by an AI" is never lost and the proposal mark of the editor has its source).

use fs_kernel_interfaces::module::RunMark;

use crate::actor::AiActor;
use crate::ask::TurnAsk;
use crate::codes::ToolRefusal;
use crate::names::{CallId, TurnId};
use crate::provider_text::ProviderText;
use crate::stop::StopReason;
use crate::text::Text;
use crate::thinking::Thinking;
use crate::tool::ToolCall;
use crate::usage::Usage;

/// What happened in a turn.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventBody {
    /// A piece of the answer text.
    Text(Text),
    /// A thinking block (summary or redacted) with its replay token.
    Thinking(Thinking),
    /// A tool call began: id and the name as the provider wrote it, for display only.
    ToolCallStarted {
        /// The id of the call.
        call: CallId,
        /// The name as the provider wrote it.
        name: ProviderText,
    },
    /// A complete tool call. PROVISIONAL until the turn's `Stop`: nothing may be decided, proposed or run before a `Stop` that is `ToolUse`.
    ToolCall(ToolCall),
    /// A tool call the adapter could not turn into a request (invalid JSON arguments, a name that was never offered). The host answers `Refused` under the same id.
    ToolCallRejected {
        /// The id of the call.
        call: CallId,
        /// Why it could not become a request.
        reason: ToolRefusal,
    },
    /// Usage so far (informational).
    Usage(Usage),
    /// The final usage of the turn; the settlement of the budget counts only this one.
    UsageFinal(Usage),
    /// The turn ended. Exactly one `Stop` or exactly one `TransportRefusal` ends a stream.
    Stop(StopReason),
}

/// Pattern: Value Object - one event with the actor and the run of the ask it answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnEvent {
    actor: AiActor,
    run: RunMark,
    turn: TurnId,
    body: EventBody,
}

impl TurnEvent {
    /// An event of the ask `ask`: actor, run and turn are the ask's.
    #[must_use]
    pub fn of(ask: &TurnAsk, body: EventBody) -> Self {
        Self {
            actor: ask.actor().clone(),
            run: ask.run().clone(),
            turn: ask.turn().clone(),
            body,
        }
    }

    /// The AI actor the answer is from.
    #[must_use]
    pub fn actor(&self) -> &AiActor {
        &self.actor
    }

    /// The run it belongs to.
    #[must_use]
    pub fn run(&self) -> &RunMark {
        &self.run
    }

    /// The turn.
    #[must_use]
    pub fn turn(&self) -> &TurnId {
        &self.turn
    }

    /// What happened.
    #[must_use]
    pub fn body(&self) -> &EventBody {
        &self.body
    }
}
