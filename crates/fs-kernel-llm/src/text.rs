//! Text that came from or goes to a model.
//!
//! Pattern: Value Object with a redacted `Debug`. Model text can hold anything the person typed or a tool read, so no `Debug` and
//! no `Display` ever shows it: only its length. It is UNTRUSTED input to whoever reads it: contract code never interprets it,
//! never uses it as a format string and never as a reason code. Reading it is `as_str`, at the edge (the chat window, the adapter).

/// Pattern: Value Object - text of a message, a delta or a tool output, marked as coming from a model, a tool or the person.
#[derive(Clone, PartialEq, Eq)]
pub struct Text(String);

impl Text {
    /// The text as given.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The text, for the outer edge only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Text(<{} bytes>)", self.0.len())
    }
}
