//! The gate between a tool call (a request) and a tool result (an outcome).
//!
//! Pattern: Chain of Responsibility (a fixed order; the first refusal ends it) behind one trait. The REAL gate is the host's
//! (the door of the components security crate); this contract fixes the order, the verdict shape and the audit. It holds NO type
//! that can carry "already allowed": no transport method and no event takes a verdict, and a `ToolResult` is only an outcome that goes
//! back to the model.

use async_trait::async_trait;
use fs_kernel_interfaces::module::{CommandFacts, RunMark};
use fs_kernel_types::{BasicRules, CommandDescription, CommandKey};

use crate::actor::AiActor;
use crate::ask::TurnAsk;
use crate::codes::ToolRefusal;
use crate::names::CallId;
use crate::tool::{ToolCall, ToolResult};

/// Pattern: Value Object - who a call is made as: the AI actor and the run of its ask. The rights are the AI ACTOR's within the
/// run, never the person's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallScope {
    actor: AiActor,
    run: RunMark,
}

impl CallScope {
    /// The scope of the ask `ask`.
    #[must_use]
    pub fn of(ask: &TurnAsk) -> Self {
        Self {
            actor: ask.actor().clone(),
            run: ask.run().clone(),
        }
    }

    /// A scope of given parts, for the fake's fault only.
    #[cfg(feature = "conformance")]
    pub(crate) fn of_parts(actor: AiActor, run: RunMark) -> Self {
        Self { actor, run }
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
}

/// Pattern: Port - what the host declares about the commands a model may ask for: the typed input of each and the declared facts
/// (`human_only`, not for AI).
pub trait ToolCatalog: Send + Sync {
    /// The declared input of the command; `None` = not declared.
    fn describe(&self, key: &CommandKey) -> Option<&CommandDescription>;
    /// The declared facts of the command; `None` = not declared.
    fn facts(&self, key: &CommandKey) -> Option<&CommandFacts>;
    /// The basic rules the arguments are checked with.
    fn rules(&self) -> &BasicRules;
}

/// What an audit line says happened.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditEntry {
    /// The call passed every rule and was run.
    Allowed,
    /// The call was refused for this reason.
    Refused(ToolRefusal),
    /// The call became a proposal.
    Proposed,
}

/// Pattern: Value Object - one audit line: actor, run, call, command and what happened. A record only: nothing in this contract takes
/// an audit line as input except [`Audit::record`], and none reads one as a right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditLine {
    actor: AiActor,
    run: RunMark,
    call: CallId,
    command: CommandKey,
    entry: AuditEntry,
}

impl AuditLine {
    /// The line for `call` of `command` in `scope`.
    #[must_use]
    pub fn new(scope: &CallScope, call: &ToolCall, entry: AuditEntry) -> Self {
        Self {
            actor: scope.actor.clone(),
            run: scope.run.clone(),
            call: call.call().clone(),
            command: call.command().clone(),
            entry,
        }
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

    /// The call id.
    #[must_use]
    pub fn call(&self) -> &CallId {
        &self.call
    }

    /// The command.
    #[must_use]
    pub fn command(&self) -> &CommandKey {
        &self.command
    }

    /// What happened.
    #[must_use]
    pub fn entry(&self) -> AuditEntry {
        self.entry
    }
}

/// Pattern: Observer - where audit lines go. Every Allow and every refusal writes one.
pub trait Audit: Send + Sync {
    /// Write the line.
    fn record(&self, line: AuditLine);
}

/// Pattern: Chain of Responsibility - decides a tool call. The ORDER, fixed: (0) the arguments are checked against the command's
/// typed input (unknown or extra argument, missing, wrong type: refused, before any rule is asked); (a) the permit profile of the
/// run (a word not listed is refused); (a') the rights are the AI actor's within the run; (b) a `human_only` word is NEVER run
/// by an AI: it becomes a proposal; a word closed to AI is refused; (c) the person's Allow, which only narrows. Tool output is
/// untrusted input to the model: nothing a tool read can raise a right or skip a step. Every Allow and refusal is an audit line.
#[async_trait]
pub trait ToolGate: Send + Sync {
    /// The result for one call. A result is never "allowed in advance": the gate runs the tool only after every step passed.
    async fn decide(&self, scope: &CallScope, call: &ToolCall) -> ToolResult;

    /// The results for the calls of ONE turn, each under its own call id, in order. A host calls this only after the turn's `Stop`
    /// was `ToolUse`.
    async fn decide_all(&self, scope: &CallScope, calls: &[ToolCall]) -> Vec<ToolResult> {
        let mut results = Vec::with_capacity(calls.len());
        for call in calls {
            results.push(self.decide(scope, call).await);
        }
        results
    }
}
