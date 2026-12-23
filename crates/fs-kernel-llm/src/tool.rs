//! A tool call as a typed REQUEST, and its result.
//!
//! Pattern: Command (a request, never an action) + Value Objects. The arguments are the typed values of an `Invocation`
//! (`module::Value`, path + text), checked by the ONE record check the doors use (`args::check_arguments`). Nothing here can carry
//! "already allowed": a result is an outcome that goes back to the model, and no path leads from it to a right.

use fs_kernel_interfaces::module::Value;
use fs_kernel_types::{CheckedName, CommandKey, KindName};

use crate::codes::ToolRefusal;
use crate::names::{CallId, ProposalId};
use crate::provider_text::ProviderText;
use crate::text::Text;

/// Pattern: Command - what the model asked for: call id, command key, and the ONE complete, parsed argument list. Untrusted: the
/// model chose every part of it.
#[derive(Clone, PartialEq, Eq)]
pub struct ToolCall {
    call: CallId,
    command: CommandKey,
    args: Vec<Value>,
}

impl ToolCall {
    /// The call `call` of the command `command` with `args`.
    #[must_use]
    pub fn new(call: CallId, command: CommandKey, args: Vec<Value>) -> Self {
        Self {
            call,
            command,
            args,
        }
    }

    /// The id the provider gave to this call.
    #[must_use]
    pub fn call(&self) -> &CallId {
        &self.call
    }

    /// The word asked for.
    #[must_use]
    pub fn command(&self) -> &CommandKey {
        &self.command
    }

    /// The arguments, untrusted until checked.
    #[must_use]
    pub fn args(&self) -> &[Value] {
        &self.args
    }
}

impl std::fmt::Debug for ToolCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.args.iter().map(|v| v.path.as_str()).collect();
        f.debug_struct("ToolCall")
            .field("call", &self.call)
            .field("command", &self.command.as_str())
            .field("args", &names)
            .finish()
    }
}

/// Pattern: Value Object - the value a tool gave back, with the KIND of the data it holds (so the not-for-remote rule can ask).
/// Untrusted input to the model: nothing a tool read can raise a right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolValue {
    kind: KindName,
    text: Text,
    parts: Vec<ToolValue>,
}

impl ToolValue {
    /// A value of data of `kind`.
    #[must_use]
    pub fn new(kind: KindName, text: Text) -> Self {
        Self {
            kind,
            text,
            parts: Vec::new(),
        }
    }

    /// The same value with a part inside it (a nested record, a member of a list, a reference that carries a kind). The kind of
    /// EVERY part counts for the not-for-remote rule.
    #[must_use]
    pub fn with_part(mut self, part: ToolValue) -> Self {
        self.parts.push(part);
        self
    }

    /// The kind of this value and of every part inside it, at any depth (walked without recursion, so no depth overflows).
    pub fn kinds(&self) -> impl Iterator<Item = &KindName> {
        let mut pending = vec![self];
        std::iter::from_fn(move || {
            let next = pending.pop()?;
            pending.extend(next.parts.iter());
            Some(&next.kind)
        })
    }

    /// The kind of the data (the top one; see [`ToolValue::kinds`] for all).
    #[must_use]
    pub fn kind(&self) -> &KindName {
        &self.kind
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &Text {
        &self.text
    }
}

/// What came of a tool call.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolOutcome {
    /// The tool ran and gave this.
    Done(ToolValue),
    /// The call was refused, with a reason code.
    Refused(ToolRefusal),
    /// The word is for a person only: the call became a proposal the person can take.
    Proposed(ProposalId),
}

impl ToolOutcome {
    /// Whether the tool ran. The ONE fail-closed reader: only `Done` says yes.
    #[must_use]
    pub fn ran(&self) -> bool {
        matches!(self, Self::Done(_))
    }
}

/// Pattern: Value Object - the verdict of the gate for one call: call id and outcome, plus the text the host wrote for the model
/// (neither provider has a typed "refused" result, so the model is TOLD in words).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolResult {
    call: CallId,
    outcome: ToolOutcome,
    model_text: Option<ProviderText>,
}

impl ToolResult {
    /// The call ran and gave `value`.
    #[must_use]
    pub fn done(call: CallId, value: ToolValue) -> Self {
        Self {
            call,
            outcome: ToolOutcome::Done(value),
            model_text: None,
        }
    }

    /// The call was refused for `reason`; `model_text` tells the model.
    #[must_use]
    pub fn refused(call: CallId, reason: ToolRefusal, model_text: ProviderText) -> Self {
        Self {
            call,
            outcome: ToolOutcome::Refused(reason),
            model_text: Some(model_text),
        }
    }

    /// The call became the proposal `proposal`; `model_text` tells the model.
    #[must_use]
    pub fn proposed(call: CallId, proposal: ProposalId, model_text: ProviderText) -> Self {
        Self {
            call,
            outcome: ToolOutcome::Proposed(proposal),
            model_text: Some(model_text),
        }
    }

    /// The id of the call it answers.
    #[must_use]
    pub fn call(&self) -> &CallId {
        &self.call
    }

    /// What came of it.
    #[must_use]
    pub fn outcome(&self) -> &ToolOutcome {
        &self.outcome
    }

    /// What the host told the model; `None` for a done call.
    #[must_use]
    pub fn model_text(&self) -> Option<&ProviderText> {
        self.model_text.as_ref()
    }
}
