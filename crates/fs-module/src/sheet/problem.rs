//! Why a `commands.toml` could not be read.
//!
//! Pattern: Value Object (a refusal is a fixed CODE plus what it is about; readable texts are text objects of the host, never made here).

use std::fmt;

/// One refusal of [`crate::read_sheet`]: a fixed `code` (`sheet-unknown-field`) and what it is about (`kind `task`: unknown field `x``).
///
/// The `about` names the place and the word, never a value that could be secret.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SheetProblem {
    /// The code, one of the `sheet-*` words.
    pub code: &'static str,
    /// The place and the word the code is about.
    pub about: String,
}

impl SheetProblem {
    pub(crate) fn new(code: &'static str, about: impl Into<String>) -> Self {
        Self {
            code,
            about: about.into(),
        }
    }
}

impl fmt::Display for SheetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.about)
    }
}

impl std::error::Error for SheetProblem {}
