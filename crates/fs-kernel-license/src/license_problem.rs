//! What is wrong with a license name.
//!
//! Pattern: Value Object - a named problem, never a sentence.

use std::fmt;

/// What is wrong with the text of a license expression, or with the use of one.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicenseProblem {
    /// Nothing was written.
    Empty,
    /// Not an SPDX expression; the bytes `from` to `to` of the text are where the reader stopped.
    Syntax {
        /// First byte of the faulty part.
        from: usize,
        /// First byte after it.
        to: usize,
    },
    /// A table key must be ONE license (with at most one exception), no `AND` or `OR`.
    NotOneLicense,
    /// The choice is not one of the alternatives of the expression.
    NotAnAlternative,
}

impl fmt::Display for LicenseProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty"),
            Self::Syntax { from, to } => write!(f, "syntax at {from}..{to}"),
            Self::NotOneLicense => f.write_str("not-one-license"),
            Self::NotAnAlternative => f.write_str("not-an-alternative"),
        }
    }
}

impl std::error::Error for LicenseProblem {}
