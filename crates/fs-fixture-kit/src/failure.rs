//! One failed rule of a run: its name and, when the kit knows it, why.
//!
//! Pattern: Value Object (the rule is the identity; the reason is a note for a person).

use crate::{Reason, RuleName};
use std::fmt;
use std::ops::Deref;

/// A rule that failed. It reads as its [`RuleName`] (`starts_with`, `contains` and so on work on it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    rule: RuleName,
    reason: Option<Reason>,
}

impl Failure {
    pub(crate) fn new(rule: RuleName, reason: Option<Reason>) -> Self {
        Self { rule, reason }
    }

    /// The rule that failed.
    #[must_use]
    pub fn rule(&self) -> &RuleName {
        &self.rule
    }

    /// Why it failed, when the kit said so.
    #[must_use]
    pub fn reason(&self) -> Option<&Reason> {
        self.reason.as_ref()
    }
}

impl Deref for Failure {
    type Target = RuleName;

    fn deref(&self) -> &RuleName {
        &self.rule
    }
}

impl AsRef<str> for Failure {
    fn as_ref(&self) -> &str {
        self.rule.as_str()
    }
}

impl fmt::Display for Failure {
    /// `rule`, or `rule: reason`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            Some(why) => write!(f, "{}: {why}", self.rule),
            None => self.rule.fmt(f),
        }
    }
}

impl PartialEq<str> for Failure {
    /// A failure is equal to the text of its rule (the reason is a note, not the identity).
    fn eq(&self, other: &str) -> bool {
        self.rule == other
    }
}

impl PartialEq<&str> for Failure {
    fn eq(&self, other: &&str) -> bool {
        *self == **other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_as_its_rule_and_says_why() {
        let f = Failure::new(RuleName::of("a.b"), Reason::new("broke").ok());
        assert!(f.starts_with("a."));
        assert_eq!(f.rule(), &RuleName::of("a.b"));
        assert_eq!(f.to_string(), "a.b: broke");
        let bare = Failure::new(RuleName::of("a.b"), None);
        assert_eq!(bare.to_string(), "a.b");
        assert_eq!(bare, "a.b");
        assert_eq!(f, "a.b");
    }
}
