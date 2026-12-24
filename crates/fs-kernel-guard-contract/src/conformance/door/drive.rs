//! How the rows drive the evaluator: through the sync shell and through the async shell.
//!
//! Pattern: Strategy - every scenario row runs once per drive with the SAME expectations, so the two shells must give the same answer.

use crate::door::{
    ActorFacts, Evaluator, HighWaterMark, Passed, ReadyMarkSource, ReadyRegistry, Refused, Target,
};

use super::fakes::{FakeMarkSource, FakeRegistry};
use crate::conformance::Report;

/// Pattern: Strategy - one way to run the evaluator on the fake registry.
pub trait Drive {
    /// The prefix of the rule names this drive reports under (`sync: `, `async: `).
    fn prefix(&self) -> &'static str;

    /// The evaluator over `registry`, with the mark given.
    fn run(
        &self,
        evaluator: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        mark: &HighWaterMark,
        target: &Target,
    ) -> Result<Passed, Refused>;

    /// The evaluator over `registry`, reading the mark fresh from `marks`.
    fn run_from(
        &self,
        evaluator: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        marks: &FakeMarkSource,
        target: &Target,
    ) -> Result<Passed, Refused>;
}

/// The synchronous shell, `Evaluator::evaluate`.
pub struct SyncDrive;

impl Drive for SyncDrive {
    fn prefix(&self) -> &'static str {
        "sync: "
    }

    fn run(
        &self,
        ev: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        mark: &HighWaterMark,
        target: &Target,
    ) -> Result<Passed, Refused> {
        ev.evaluate(registry, facts, mark, target)
    }

    fn run_from(
        &self,
        ev: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        marks: &FakeMarkSource,
        target: &Target,
    ) -> Result<Passed, Refused> {
        ev.evaluate_from(registry, facts, marks, target)
    }
}

/// The asynchronous shell, `Evaluator::evaluate_async`, over the sync fake through the ready adapters.
pub struct AsyncDrive;

impl Drive for AsyncDrive {
    fn prefix(&self) -> &'static str {
        "async: "
    }

    fn run(
        &self,
        ev: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        mark: &HighWaterMark,
        target: &Target,
    ) -> Result<Passed, Refused> {
        futures::executor::block_on(ev.evaluate_async(
            &ReadyRegistry(registry),
            facts,
            mark,
            target,
        ))
    }

    fn run_from(
        &self,
        ev: &Evaluator,
        registry: &FakeRegistry,
        facts: &dyn ActorFacts,
        marks: &FakeMarkSource,
        target: &Target,
    ) -> Result<Passed, Refused> {
        futures::executor::block_on(ev.evaluate_from_async(
            &ReadyRegistry(registry),
            facts,
            &ReadyMarkSource(marks),
            target,
        ))
    }
}

/// Pattern: Collecting Parameter - the report, with the name of the drive in front of every rule.
pub struct Checks<'a> {
    report: &'a mut Report,
    prefix: &'static str,
}

impl<'a> Checks<'a> {
    /// Checks reported under `prefix`.
    pub fn new(report: &'a mut Report, prefix: &'static str) -> Self {
        Self { report, prefix }
    }

    /// One check; see [`Report::ensure`].
    pub fn ensure(&mut self, ok: bool, rule: &str) {
        self.report.ensure(ok, &format!("{}{rule}", self.prefix));
    }

    /// One failed check; see [`Report::fail`].
    pub fn fail(&mut self, rule: &str, reason: Option<&str>) {
        self.report.fail(&format!("{}{rule}", self.prefix), reason);
    }
}
