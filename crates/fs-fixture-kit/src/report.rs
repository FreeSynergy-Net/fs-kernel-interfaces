//! The result of one run of a conformance kit, the same for every kit.
//!
//! Pattern: Value Object (a kit tells it what it checked; it says whether the provider is conformant).

use crate::RuleName;

/// The failed, skipped and unverifiable rules of a run; empty `failures` means nothing broke.
///
/// `#[non_exhaustive]`: only a run builds it (`Report::default()` and the methods); everyone may read the fields.
///
/// ```compile_fail,E0639
/// let _ = fs_fixture_kit::Report { failures: vec![], skipped: vec![], unverifiable: vec![], checked: 0 };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<RuleName>,
    /// Rules a fixture could not set up; not a failure, but not proven either.
    pub skipped: Vec<RuleName>,
    /// Rules that CANNOT be checked on this provider (it offers no way in that the rule needs). Its own result,
    /// never a pass: a provider with entries here is not fully conformant.
    pub unverifiable: Vec<RuleName>,
    /// How many checks ran (a rule whose setup ended early is not counted).
    pub checked: usize,
}

impl Report {
    /// One check ran; it failed when `ok` is false.
    pub fn ensure(&mut self, ok: bool, rule: &str) {
        self.checked += 1;
        if !ok {
            self.failures.push(RuleName::of(rule));
        }
    }

    /// Note a rule the fixture could not set up.
    pub fn skip(&mut self, rule: &str) {
        self.skipped.push(RuleName::of(rule));
    }

    /// Note a rule this provider cannot be checked on.
    pub fn unverifiable(&mut self, rule: &str) {
        self.unverifiable.push(RuleName::of(rule));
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
        assert_eq!(r.checked, 2);
        assert_eq!(r.failures, [RuleName::of("b: broke")]);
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
        u.unverifiable("u");
        assert!(!u.is_complete(), "unverifiable");
    }

    #[test]
    fn a_blank_rule_still_fails() {
        let mut r = Report::default();
        r.ensure(false, " ");
        assert_eq!(r.failures.len(), 1);
    }
}
