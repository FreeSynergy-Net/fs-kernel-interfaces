//! The stretch of time a forecast is asked for.
//!
//! Pattern: Value Object - two instants in order, valid on construction.

use fs_kernel_types::{TypeProblem, Utc};

/// Pattern: Value Object - from an instant to a later (or the same) instant, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeWindow {
    from: Utc,
    to: Utc,
}

impl TimeWindow {
    /// The window from `from` to `to`.
    ///
    /// # Errors
    /// `OutOfRange`: `to` is before `from`.
    pub fn new(from: Utc, to: Utc) -> Result<Self, TypeProblem> {
        if to < from {
            Err(TypeProblem::OutOfRange)
        } else {
            Ok(Self { from, to })
        }
    }

    /// The first instant.
    #[must_use]
    pub fn from(&self) -> Utc {
        self.from
    }

    /// The last instant.
    #[must_use]
    pub fn to(&self) -> Utc {
        self.to
    }

    /// Whether `instant` lies in the window (both ends count).
    #[must_use]
    pub fn contains(&self, instant: Utc) -> bool {
        self.from <= instant && instant <= self.to
    }
}
