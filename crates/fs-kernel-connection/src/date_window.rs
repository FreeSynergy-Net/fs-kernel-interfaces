//! A window of dates as a parameter of a source.
//!
//! Pattern: Value Object - two instants in order.

use fs_kernel_types::{TypeProblem, Utc};

/// Pattern: Value Object - the window `from` (inclusive) to `to` (exclusive) a source is asked about; `from` is before `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateWindow {
    from: Utc,
    to: Utc,
}

impl DateWindow {
    /// The window from `from` to `to`.
    ///
    /// # Errors
    /// [`TypeProblem::Character`] when `from` is not before `to`.
    pub fn new(from: Utc, to: Utc) -> Result<Self, TypeProblem> {
        if from >= to {
            return Err(TypeProblem::Character);
        }
        Ok(Self { from, to })
    }

    /// The text that names this window in a cache key.
    pub(crate) fn key(self) -> String {
        format!("dates:{}..{}", self.from.millis(), self.to.millis())
    }
}
