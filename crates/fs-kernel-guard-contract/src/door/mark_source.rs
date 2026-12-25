//! Where the evaluator reads the mark from.
//!
//! Pattern: Port (read-only) - the mark lives outside the store; the door only reads it.

use std::future::Future;
use std::pin::Pin;

use super::HighWaterMark;

/// Why the mark could not be read. Every one refuses (`MarkUnreadable`): no mark, no pass.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkReadError {
    /// The mark cannot be read (file missing, not readable, not the owner's).
    Unreadable,
    /// The mark was read but is not a mark.
    Malformed,
}

/// Pattern: Port - the READ-ONLY source of the [`HighWaterMark`]. CONTRACT: the evaluator reads it FRESH at every call (no copy
/// is taken at start and none is kept), and a read error refuses. The WRITER is the host or starter (an owner-only file), never the
/// module that stores the guards: this port has no write method on purpose. The human-only edit command asks the host through the
/// narrow [`MarkWriter`](super::MarkWriter) port (it only raises: no lower port exists, a removal raises the revision), not through this one.
pub trait MarkSource: Send + Sync {
    /// The mark as it is NOW.
    ///
    /// # Errors
    /// [`MarkReadError`]: the door refuses.
    fn mark(&self) -> Result<HighWaterMark, MarkReadError>;
}

/// A borrowed source is the source.
impl<T: MarkSource + ?Sized> MarkSource for &T {
    fn mark(&self) -> Result<HighWaterMark, MarkReadError> {
        (**self).mark()
    }
}

/// The mark that is on its way: a boxed local future (no `Send`, no runtime), as [`Reading`](super::Reading).
pub type MarkReading<'a> = Pin<Box<dyn Future<Output = Result<HighWaterMark, MarkReadError>> + 'a>>;

/// Pattern: Port (asynchronous kind) - the same contract as [`MarkSource`]: read fresh at every call, an error refuses, no writer.
pub trait MarkSourceAsync: Send + Sync {
    /// As [`MarkSource::mark`].
    fn mark_async(&self) -> MarkReading<'_>;
}

/// Pattern: Adapter - a synchronous source where an asynchronous one is wanted.
#[derive(Clone, Copy, Debug)]
pub struct ReadyMarkSource<S>(pub S);

impl<S: MarkSource> MarkSourceAsync for ReadyMarkSource<S> {
    fn mark_async(&self) -> MarkReading<'_> {
        Box::pin(std::future::ready(self.0.mark()))
    }
}
