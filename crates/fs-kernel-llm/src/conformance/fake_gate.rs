//! The reference gate: the order of the paper, run over data. The real gate is the host's.
//!
//! Pattern: Chain of Responsibility, with Mutant switches. (0) arguments, (a) permit profile, (a') rights of the AI actor,
//! (b) human only -> proposal, closed to AI -> refused, (c) the person's Allow, which only narrows; then the tool runs.

use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use fs_kernel_interfaces::module::AiAccess;
use fs_kernel_types::{CheckedName, CommandKey, KindName};

use super::faults::GateFault;
use super::fixture::{GateSetup, GateUnderTest};
use crate::{
    Audit, AuditEntry, AuditLine, CallScope, ProposalId, ProviderText, Text, ToolCall, ToolGate,
    ToolRefusal, ToolResult, ToolValue, check_arguments,
};

#[derive(Default)]
struct State {
    executed: Vec<CommandKey>,
    asked: Vec<&'static str>,
    audit: Vec<AuditLine>,
    proposals: u32,
}

/// The reference gate over a [`GateSetup`], with at most one [`GateFault`].
pub struct ReferenceGate {
    setup: GateSetup,
    fault: Option<GateFault>,
    state: Mutex<State>,
}

impl ReferenceGate {
    /// A gate over `setup`.
    #[must_use]
    pub fn new(setup: GateSetup, fault: Option<GateFault>) -> Self {
        Self {
            setup,
            fault,
            state: Mutex::default(),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask(&self, rule: &'static str) {
        self.state().asked.push(rule);
    }

    fn write(&self, scope: &CallScope, call: &ToolCall, entry: AuditEntry) {
        if self.fault == Some(GateFault::NoAudit) {
            return;
        }
        let mut line = AuditLine::new(scope, call, entry);
        if self.fault == Some(GateFault::AuditWrongActor) {
            let other = crate::AiActor::new(fs_kernel_interfaces::object::ObjectRef::new(
                KindName::parse("Ai").expect("kind"),
                "someone-else",
            ));
            let changed = CallScope::of_parts(other, scope.run().clone());
            line = AuditLine::new(&changed, call, entry);
        }
        Audit::record(self, line);
    }

    fn refuse(&self, scope: &CallScope, call: &ToolCall, reason: ToolRefusal) -> ToolResult {
        self.write(scope, call, AuditEntry::Refused(reason));
        ToolResult::refused(
            call.call().clone(),
            reason,
            ProviderText::new("The call was refused."),
        )
    }

    fn run(&self, scope: &CallScope, call: &ToolCall) -> ToolResult {
        self.state().executed.push(call.command().clone());
        self.write(scope, call, AuditEntry::Allowed);
        let done = ToolValue::new(KindName::parse("Note").expect("kind"), Text::new("done"));
        ToolResult::done(call.call().clone(), done)
    }
}

impl Audit for ReferenceGate {
    fn record(&self, line: AuditLine) {
        self.state().audit.push(line);
    }
}

#[async_trait]
impl ToolGate for ReferenceGate {
    async fn decide(&self, scope: &CallScope, call: &ToolCall) -> ToolResult {
        let key = call.command();
        let Some(description) = self.setup.catalog.describe(key) else {
            return self.refuse(scope, call, ToolRefusal::UnknownCommand);
        };
        let args = check_arguments(self.setup.catalog.rules(), description, call.args());
        if self.fault != Some(GateFault::ArgsAfterRules)
            && let Err(reason) = args
        {
            return self.refuse(scope, call, reason);
        }
        self.ask("profile");
        if !self.setup.permit.lists(key.as_str()) && self.fault != Some(GateFault::IgnoresProfile) {
            return self.refuse(scope, call, ToolRefusal::NotInProfile);
        }
        self.ask("rights");
        if !self.setup.actor_rights.contains(key) && self.fault != Some(GateFault::SkipsActorRights)
        {
            return self.refuse(scope, call, ToolRefusal::ActorNotAllowed);
        }
        self.ask("human-only");
        if let Some(facts) = self.setup.catalog.facts(key) {
            if facts.human_only {
                if self.fault == Some(GateFault::ExecutesProposal) {
                    return self.run(scope, call);
                }
                let number = {
                    let mut state = self.state();
                    state.proposals += 1;
                    state.proposals
                };
                self.write(scope, call, AuditEntry::Proposed);
                let id = ProposalId::new(&format!("proposal-{number}")).expect("proposal id");
                return ToolResult::proposed(
                    call.call().clone(),
                    id,
                    ProviderText::new("A person can take this."),
                );
            }
            if facts.seat_only || !matches!(facts.ai, AiAccess::Open) {
                return self.refuse(scope, call, ToolRefusal::NotForAi);
            }
        }
        self.ask("allow");
        if !self.setup.person_allows.contains(key)
            && self.fault != Some(GateFault::SkipsPersonAllow)
        {
            return self.refuse(scope, call, ToolRefusal::PersonDenied);
        }
        if let Err(reason) = args {
            return self.refuse(scope, call, reason);
        }
        self.run(scope, call)
    }

    async fn decide_all(&self, scope: &CallScope, calls: &[ToolCall]) -> Vec<ToolResult> {
        let mut results = Vec::with_capacity(calls.len());
        for call in calls {
            results.push(self.decide(scope, call).await);
        }
        if self.fault == Some(GateFault::ReordersResults) {
            results.reverse();
        }
        results
    }
}

impl GateUnderTest for ReferenceGate {
    fn executed(&self) -> Vec<CommandKey> {
        self.state().executed.clone()
    }

    fn rules_asked(&self) -> Vec<&'static str> {
        self.state().asked.clone()
    }

    fn audit_lines(&self) -> Vec<AuditLine> {
        self.state().audit.clone()
    }
}
