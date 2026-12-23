//! The two names a grant is made of besides the recipient: the tool and the place in its result.
//!
//! Pattern: Value object (parse, don't validate) - text becomes a [`ToolName`] or a [`PlacePath`] once, at the edge, with the check
//! inside; an empty, blank or malformed name cannot exist, so a grant for one cannot exist either. Both are compared whole and
//! exactly: `entries` is not `entries.text`. The place type stays here and does not reuse `fs_kernel_types::FieldPath`: that one names
//! one field of a description record, this one names a dotted place in a tool result.

use std::fmt;

/// Does `text` hold only what a name may hold: something, and no whitespace or control character anywhere?
fn is_plain(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// The name of a tool, as the table writes it (`tasks.add`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToolName(String);

impl ToolName {
    /// The name `text`; `None` for empty text, blank text, whitespace or a control character anywhere in it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        is_plain(text).then(|| Self(text.to_owned()))
    }

    /// The name as the table writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToolName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A place in the result of a tool, names as the schema writes them, joined by dots (`entries.text`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlacePath(String);

impl PlacePath {
    /// The place `text`; `None` for empty or blank text, whitespace or a control character anywhere in it, and an empty step
    /// (a leading, trailing or doubled dot).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (is_plain(text) && text.split('.').all(|step| !step.is_empty()))
            .then(|| Self(text.to_owned()))
    }

    /// The place as the schema writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PlacePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
