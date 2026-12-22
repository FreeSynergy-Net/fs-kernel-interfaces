//! A limit on how long a fetch may take.
//!
//! Pattern: Value Object - a duration that is never zero and never above a floor ceiling.

use std::time::Duration;

use fs_kernel_types::TypeProblem;

/// The ceiling no sheet or control may lift: two minutes (a floor in code).
pub const TIME_CAP_CEILING: Duration = Duration::from_mins(2);

/// Pattern: Value Object - the longest a fetch may take, above zero up to [`TIME_CAP_CEILING`]. There is no "no cap" (M-b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeCap(Duration);

impl TimeCap {
    /// A cap of `limit`.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`] for zero, [`TypeProblem::TooLong`] above the ceiling.
    pub fn new(limit: Duration) -> Result<Self, TypeProblem> {
        if limit.is_zero() {
            Err(TypeProblem::Empty)
        } else if limit > TIME_CAP_CEILING {
            Err(TypeProblem::TooLong)
        } else {
            Ok(Self(limit))
        }
    }

    /// The cap.
    #[must_use]
    pub fn duration(self) -> Duration {
        self.0
    }

    /// The stricter of two caps.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }
}
