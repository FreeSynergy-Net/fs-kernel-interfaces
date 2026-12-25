//! The in-memory writer of the mark.
//!
//! Pattern: Fake (a mark held in memory with compare and set, as the file of the starter does it).

use std::sync::Mutex;

use crate::door::{
    HighWaterMark, HumanDecision, MarkReadError, MarkSource, MarkWriteError, MarkWriter,
};

/// Pattern: Fake - a [`MarkWriter`] and the [`MarkSource`] that reads what it wrote, both over one mark held in memory. It starts
/// with NO mark (as a file that does not exist yet): reading it fails until `birth` or a first write.
#[derive(Default)]
pub struct FakeMarkWriter {
    held: Mutex<Option<HighWaterMark>>,
}

impl FakeMarkWriter {
    /// A writer with no mark yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The mark held now, if any.
    #[must_use]
    pub fn held(&self) -> Option<HighWaterMark> {
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl MarkWriter for FakeMarkWriter {
    fn raise(
        &self,
        _: &HumanDecision,
        expected: &HighWaterMark,
        next: &HighWaterMark,
    ) -> Result<(), MarkWriteError> {
        let mut held = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.as_ref() != Some(expected) {
            return Err(MarkWriteError::Conflict);
        }
        if !next.is_forward_of(expected) {
            return Err(MarkWriteError::NotForward);
        }
        *held = Some(next.clone());
        Ok(())
    }

    fn birth(&self, _: &HumanDecision) -> Result<(), MarkWriteError> {
        let mut held = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.is_some() {
            return Err(MarkWriteError::Conflict);
        }
        *held = Some(HighWaterMark::never());
        Ok(())
    }
}

impl MarkSource for FakeMarkWriter {
    fn mark(&self) -> Result<HighWaterMark, MarkReadError> {
        self.held().ok_or(MarkReadError::Unreadable)
    }
}
