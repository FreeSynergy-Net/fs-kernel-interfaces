//! The status of a refusal.
//!
//! Pattern: Value Object - a number that was checked once is an object from there on.

use std::fmt;

use fs_types::TypeProblem;

/// Pattern: Value Object - the HTTP-like status of a problem kind, 400 to 599. No `Default`: there is no empty status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Status(u16);

impl Status {
    /// The status `code`. `const`, so a problem kind can hold its status as a constant.
    ///
    /// # Errors
    /// `OutOfRange`: `code` is not in 400 to 599 (what is no failure is no status of a refusal).
    pub const fn new(code: u16) -> Result<Self, TypeProblem> {
        if code < 400 || code > 599 {
            return Err(TypeProblem::OutOfRange);
        }
        Ok(Self(code))
    }

    /// The number, for the outer edge only (wire, message).
    #[must_use]
    pub const fn code(self) -> u16 {
        self.0
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
