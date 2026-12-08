//! The kit of [`CheckedName`]: what every checked name keeps, run by the test of each one.
//!
//! Pattern: Specification (one check, run by every implementor).

use fs_types::TypeProblem;

use super::CheckedName;

/// Pattern: Value Object - one broken rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NameFault {
    /// The rule: `good-refused`, `changed`, `bad-accepted`, `wrong-problem`, `edge-differs`, `edge-repeats-text`.
    pub rule: &'static str,
    /// The sample that broke it.
    pub about: String,
}

/// Runs the rules of `N` over `good` (accepted and read back unchanged) and `bad` (refused with exactly that problem; the
/// refusal of [`CheckedName::at_edge`] is `bad-arguments` and does not repeat the text). The empty text is always asked.
/// Empty answer = green.
#[must_use]
pub fn check_name<N: CheckedName>(good: &[&str], bad: &[(&str, TypeProblem)]) -> Vec<NameFault> {
    let _ = (good, bad);
    todo!("0.7.0 package 1")
}
