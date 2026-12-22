//! The name of a place a feed reads.
//!
//! Pattern: Value Object - parse, don't validate: a place name is one non-empty line.

use std::fmt;

use fs_kernel_types::TypeProblem;

use crate::Source;

/// Pattern: Value Object - where a file or an object of a feed lives, as the feed names it (a file name inside the
/// watched folder). One non-empty line, no control character.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlaceName(String);

impl PlaceName {
    /// The place `text`.
    ///
    /// # Errors
    /// `Empty` for no text; `Character` for a control character.
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.chars().any(char::is_control) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The place a [`Source`] reads (its address, else its id; a source with neither is the place `-`).
    #[must_use]
    pub fn of_source(source: &Source) -> Self {
        Self::parse(&source.url)
            .or_else(|_| Self::parse(&source.id.0))
            .unwrap_or_else(|_| Self("-".to_owned()))
    }

    /// The place as written, for the outer edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PlaceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
