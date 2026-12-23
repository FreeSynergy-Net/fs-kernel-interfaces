//! The name of one rule of a conformance kit, checked once when it is made.
//!
//! Pattern: Value Object (a non-empty, trimmed text; the kit's wording stays the identity of the rule).

use std::fmt;
use std::ops::Deref;

/// What a blank rule text becomes in a report: a rule that names nothing is still counted, never dropped.
const UNNAMED: &str = "(unnamed rule)";

/// The text of a rule is empty (or only white space).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyRule;

impl fmt::Display for EmptyRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a rule needs a name")
    }
}

impl std::error::Error for EmptyRule {}

/// A rule of a conformance kit, such as `history: paging with a cursor` or `names.bad`.
///
/// Non-empty and trimmed. It reads as text (`Deref<Target = str>`), so a test may ask `starts_with` or `contains`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RuleName(String);

impl RuleName {
    /// Parse the text of a rule.
    ///
    /// # Errors
    /// [`EmptyRule`] when the text is empty or only white space.
    pub fn new(text: &str) -> Result<Self, EmptyRule> {
        let text = text.trim();
        if text.is_empty() {
            Err(EmptyRule)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    /// The rule of a text a run must never lose: a blank text is named `(unnamed rule)`, so the failure still shows.
    #[must_use]
    pub fn of(text: &str) -> Self {
        Self::new(text).unwrap_or_else(|_| Self(UNNAMED.to_owned()))
    }

    /// The text of the rule.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for RuleName {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for RuleName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RuleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<str> for RuleName {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for RuleName {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for RuleName {
    fn eq(&self, other: &String) -> bool {
        self.0 == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_trimmed_and_not_empty() {
        assert_eq!(RuleName::new("  names.bad ").unwrap().as_str(), "names.bad");
        assert_eq!(RuleName::new(""), Err(EmptyRule));
        assert_eq!(RuleName::new(" \t\n"), Err(EmptyRule));
    }

    #[test]
    fn a_blank_text_is_still_named() {
        assert_eq!(RuleName::of("  "), UNNAMED);
        assert_eq!(RuleName::of("a: b"), "a: b");
    }

    #[test]
    fn reads_as_text() {
        let r = RuleName::of("history: paging with a cursor");
        assert!(r.starts_with("history"));
        assert!(r.contains("cursor"));
        assert_eq!(r.to_string(), "history: paging with a cursor");
    }
}
