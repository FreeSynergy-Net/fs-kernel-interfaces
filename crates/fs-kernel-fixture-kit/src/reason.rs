//! Why a rule failed, as text for a person; checked once when it is made.
//!
//! Pattern: Value Object (a non-empty, trimmed text).

use std::fmt;
use std::ops::Deref;

/// The text of a reason is empty (or only white space).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyReason;

impl fmt::Display for EmptyReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a reason needs a text")
    }
}

impl std::error::Error for EmptyReason {}

/// What went wrong in a failed rule, such as `wrong error NotFound`. Non-empty and trimmed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Reason(String);

impl Reason {
    /// Parse the text of a reason.
    ///
    /// # Errors
    /// [`EmptyReason`] when the text is empty or only white space.
    pub fn new(text: &str) -> Result<Self, EmptyReason> {
        let text = text.trim();
        if text.is_empty() {
            Err(EmptyReason)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    /// The text of the reason.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for Reason {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_trimmed_and_not_empty() {
        assert_eq!(Reason::new(" no way ").unwrap().as_str(), "no way");
        assert_eq!(Reason::new("  "), Err(EmptyReason));
    }
}
