//! A limit on the size of an answer.
//!
//! Pattern: Value Object - a count of bytes that is never zero and never above a floor ceiling.

use fs_kernel_types::TypeProblem;

/// The ceiling no sheet or control may lift: 64 MiB (a floor in code).
pub const BYTE_CAP_CEILING: usize = 64 * 1024 * 1024;

/// Pattern: Value Object - the most bytes an answer may hold, 1 to [`BYTE_CAP_CEILING`]. There is no "no cap": every fetch has one (M-b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ByteCap(usize);

impl ByteCap {
    /// A cap of `bytes`.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`] for zero, [`TypeProblem::TooLong`] above the ceiling.
    pub fn new(bytes: usize) -> Result<Self, TypeProblem> {
        match bytes {
            0 => Err(TypeProblem::Empty),
            n if n > BYTE_CAP_CEILING => Err(TypeProblem::TooLong),
            n => Ok(Self(n)),
        }
    }

    /// The cap in bytes.
    #[must_use]
    pub fn bytes(self) -> usize {
        self.0
    }

    /// The stricter of two caps.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }
}
