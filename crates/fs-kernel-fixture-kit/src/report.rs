//! The result of one run of a conformance kit, the same for every kit.
//!
//! Pattern: Collecting Parameter (a kit tells it what it checked; the kit's runner owns it and only adds; the guarantee is by what is handed out).

use crate::{Failure, Reason, RuleName};

/// The failed, skipped and unverifiable rules of a run.
///
/// The fields are private and the API only ADDS (`ensure`, `fail`, `skip`, `cannot_verify`): there is no `clear`,
/// `reset` or edit method, so a rule cannot remove a failure or invent a pass through it. Read it with the accessors.
///
/// What holds is held by what is handed out, not by the type: only the owner (the kit's runner) holds the
/// `&mut Report`; it gives fixtures and rules only what they need, never the report. The type is `Default` and
/// `Clone`, so a holder of a `&mut Report` could still overwrite it (`*r = Report::default()`); keep the
/// `&mut` inside the runner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    passed: Vec<RuleName>,
    failures: Vec<Failure>,
    skipped: Vec<RuleName>,
    unverifiable: Vec<RuleName>,
    checked: usize,
}

impl Report {
    /// One check ran; it failed (without a reason) when `ok` is false.
    pub fn ensure(&mut self, ok: bool, rule: &str) {
        if !ok {
            self.fail(rule, None);
            return;
        }
        self.checked += 1;
        self.passed.push(RuleName::of(rule));
    }

    /// One check ran and failed; `reason` says why (blank text is no reason). The one place a failure is added.
    pub fn fail(&mut self, rule: &str, reason: Option<&str>) {
        self.checked += 1;
        self.failures.push(Failure::new(
            RuleName::of(rule),
            reason.and_then(|r| Reason::new(r).ok()),
        ));
    }

    /// Note a rule the fixture could not set up; not a failure, but not proven either.
    pub fn skip(&mut self, rule: &str) {
        self.skipped.push(RuleName::of(rule));
    }

    /// Note a rule this provider cannot be checked on (it offers no way in that the rule needs). Its own result,
    /// never a pass.
    pub fn cannot_verify(&mut self, rule: &str) {
        self.unverifiable.push(RuleName::of(rule));
    }

    /// The checks that held, in the order they ran (a rule with several checks is named once per check).
    #[must_use]
    pub fn passed(&self) -> &[RuleName] {
        &self.passed
    }

    /// The rules that failed.
    #[must_use]
    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }

    /// The rules a fixture could not set up.
    #[must_use]
    pub fn skipped(&self) -> &[RuleName] {
        &self.skipped
    }

    /// The rules that cannot be checked on this provider.
    #[must_use]
    pub fn unverifiable(&self) -> &[RuleName] {
        &self.unverifiable
    }

    /// How many checks ran (a rule whose setup ended early is not counted).
    #[must_use]
    pub fn checked(&self) -> usize {
        self.checked
    }

    /// Whether the rule failed.
    #[must_use]
    pub fn failed(&self, rule: &str) -> bool {
        self.failures.iter().any(|f| f.rule() == rule)
    }

    /// Fully conformant: something ran, nothing failed, nothing was skipped or unverifiable. A skipped or
    /// unverifiable rule never counts as conformant.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.checked > 0
            && self.failures.is_empty()
            && self.skipped.is_empty()
            && self.unverifiable.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_names_the_failures() {
        let mut r = Report::default();
        r.ensure(true, "a");
        r.ensure(false, "b: broke");
        assert_eq!(r.checked(), 2);
        assert_eq!(r.failures().len(), 1);
        assert_eq!(r.passed().len(), 1);
        assert!(r.failed("b: broke"));
        assert!(!r.is_complete());
    }

    #[test]
    fn complete_needs_a_check_and_no_gaps() {
        let mut r = Report::default();
        assert!(!r.is_complete(), "nothing ran");
        r.ensure(true, "a");
        assert!(r.is_complete());
        r.skip("s");
        assert!(!r.is_complete(), "skipped");
        let mut u = Report::default();
        u.ensure(true, "a");
        u.cannot_verify("u");
        assert!(!u.is_complete(), "unverifiable");
    }

    #[test]
    fn a_failure_keeps_its_reason() {
        let mut r = Report::default();
        r.fail("x", Some("wrong error NotFound"));
        r.fail("y", Some("  "));
        assert_eq!(
            r.failures()[0].reason().unwrap().as_str(),
            "wrong error NotFound"
        );
        assert!(r.failures()[1].reason().is_none());
        assert_eq!(r.checked(), 2);
    }

    #[test]
    fn a_blank_rule_still_fails() {
        let mut r = Report::default();
        r.ensure(false, " ");
        assert_eq!(r.failures().len(), 1);
    }
}
