//! Where the mark is written.
//!
//! Pattern: Port (write, narrow) - the one way the mark moves, and only a person's decision can call it.

use super::{HighWaterMark, HumanDecision};

/// Why the mark was not written. Every one leaves the mark as it was.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkWriteError {
    /// The mark is not what the caller expected (another command wrote it first), or, for birth, a mark already exists.
    Conflict,
    /// The next mark is not strictly forward: its revision is not higher than the expected one (or it is the highest number, where no
    /// higher revision could follow).
    NotForward,
    /// The mark cannot be written (no place, no right, a failed write).
    Unwritable,
}

impl std::fmt::Display for MarkWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Conflict => "the mark is not what was expected",
            Self::NotForward => "the next mark does not move forward",
            Self::Unwritable => "the mark cannot be written",
        })
    }
}

impl std::error::Error for MarkWriteError {}

/// Pattern: Port - the WRITER of the [`HighWaterMark`], beside the read-only `MarkSource`. CONTRACT: every call needs the
/// [`HumanDecision`] of a person (a value only the door makes) BY VALUE: the call consumes it, so one decision is one write; a run, a job, an AI seat or a module cannot form the call; an
/// implementation checks the decision's kind of caller again on its own side as a second line. The mark only moves FORWARD (a
/// guard removal raises the revision too; no port lowers it), it is written with compare and set, and a refused call leaves it as it was.
/// The reader that implements `MarkSource` must see what a successful call wrote at its very next read.
pub trait MarkWriter: Send + Sync {
    /// Move the mark from `expected` to `next`.
    ///
    /// # Errors
    /// [`MarkWriteError`]: `Conflict` (the mark is not `expected`), `NotForward` (see [`HighWaterMark::is_forward_of`]), `Unwritable`.
    fn raise(
        &self,
        decision: HumanDecision,
        expected: &HighWaterMark,
        next: &HighWaterMark,
    ) -> Result<(), MarkWriteError>;

    /// The first write ONCE: the mark of a store that never had guards ([`HighWaterMark::never`]). It is its own act, never
    /// `raise` from an invented `expected`, and called only by the step that makes the person's first state.
    ///
    /// # Errors
    /// [`MarkWriteError`]: `Conflict` when a mark already exists (it is never overwritten), `Unwritable`.
    fn birth(&self, decision: HumanDecision) -> Result<(), MarkWriteError>;
}
