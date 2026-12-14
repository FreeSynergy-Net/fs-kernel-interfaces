//! The context every kit of this crate shares: the report and the small helpers of a rule.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule, never a panic; a panic of the object under
//! test is a failure of the rule too). The `Cx` holds the only `&mut Report` of a run.

use std::panic::{AssertUnwindSafe, catch_unwind};

use fs_kernel_fixture_kit::Report;
#[cfg(feature = "generated")]
use fs_kernel_fixture_kit::Supported;

/// The report of one run and the helpers that write to it.
#[derive(Default)]
pub(crate) struct Cx {
    report: Report,
}

impl Cx {
    pub(crate) fn into_report(self) -> Report {
        self.report
    }

    /// One check: it held, or it failed and `why` (made only then) says what was seen instead.
    pub(crate) fn expect(&mut self, ok: bool, rule: &str, why: impl FnOnce() -> String) {
        if ok {
            self.report.ensure(true, rule);
        } else {
            self.report.fail(rule, Some(&why()));
        }
    }

    pub(crate) fn fail(&mut self, rule: &str, why: &str) {
        self.report.fail(rule, Some(why));
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skip(rule);
    }

    /// Runs `ask`; a panic is a failure of the rule and the answer is lost.
    pub(crate) fn guarded<T>(&mut self, rule: &str, ask: impl FnOnce() -> T) -> Option<T> {
        let answer = catch_unwind(AssertUnwindSafe(ask));
        if answer.is_err() {
            self.fail(rule, "the object under test panicked");
        }
        answer.ok()
    }

    /// The answer of a fixture hook is never dropped: `Done` is fine (true), `Unsupported` skips the rule
    /// (false), `Failed` fails it (false).
    #[cfg(feature = "generated")]
    pub(crate) fn hook(&mut self, rule: &str, answer: Supported) -> bool {
        match answer {
            Supported::Done => true,
            Supported::Unsupported => {
                self.skip(&format!("{rule}: the fixture cannot do the step"));
                false
            }
            Supported::Failed(why) => {
                self.fail(&format!("{rule}: setup"), &why);
                false
            }
        }
    }
}
