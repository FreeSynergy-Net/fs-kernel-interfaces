//! The context of a conformance run: the fixture, the report and the small helpers the rules share.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule, never a panic).

use super::fixture::ConformanceFixture;
use crate::Stage;
use fs_fixture_kit::Supported;
use fs_interfaces::module::{NamedKind, Refusal};
use fs_interfaces::object::Node;

/// The failed and the skipped rules of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
#[must_use]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// Rules a fixture could not set up; not a failure, but not proven either.
    pub skipped: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

impl Report {
    /// Fully conformant: nothing failed, nothing skipped.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty() && self.skipped.is_empty()
    }
}

/// Fixture and report of one run.
pub(crate) struct Cx<'a> {
    pub fx: &'a dyn ConformanceFixture,
    pub report: Report,
}

/// Whether the answer is a refusal of this kind.
pub(crate) fn refused<T>(answer: &Result<T, Refusal>, kind: &NamedKind) -> bool {
    answer.as_ref().err().is_some_and(|r| r.is(kind))
}

impl<'a> Cx<'a> {
    pub(crate) fn new(fx: &'a dyn ConformanceFixture) -> Self {
        Self {
            fx,
            report: Report::default(),
        }
    }

    pub(crate) fn ensure(&mut self, ok: bool, rule: &str) {
        self.report.checked += 1;
        if !ok {
            self.report.failures.push(rule.to_owned());
        }
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skipped.push(rule.to_owned());
    }

    /// A fresh stage that already shows `scene`; a refusal is a failure of the setup, not a panic.
    pub(crate) fn shown(&mut self, scene: &Node, rule: &str) -> Option<Box<dyn Stage>> {
        let mut stage = self.fx.stage();
        let shown = stage.show(scene);
        self.ensure(shown.is_ok(), &format!("{rule}: setup, show the tree"));
        shown.ok().map(|()| stage)
    }

    /// Make the stage report `signal`. `false` = cannot (skipped) or failed (failed rule).
    pub(crate) fn cause(
        &mut self,
        stage: &mut dyn Stage,
        signal: &crate::Signal,
        rule: &str,
    ) -> bool {
        match self.fx.cause(stage, signal) {
            Supported::Done => true,
            Supported::Unsupported => {
                self.skip(rule);
                false
            }
            Supported::Failed(why) => {
                self.ensure(
                    false,
                    &format!("{rule}: the fixture failed to cause a signal: {why}"),
                );
                false
            }
        }
    }
}
