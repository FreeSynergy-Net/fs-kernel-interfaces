//! The display name as one line of text.
//!
//! Pattern: Value Object (parse once: white space, newlines included, collapses to single spaces, so a name is always one line).

/// A display name that is never blank and never spans a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// Make a name from any text: every run of white space (a newline too) becomes one space, the edges are trimmed.
    /// `None` for a blank text.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        (!one_line.is_empty()).then_some(Self(one_line))
    }

    /// The name, one line.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}
