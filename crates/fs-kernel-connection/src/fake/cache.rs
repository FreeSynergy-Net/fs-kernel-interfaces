//! What the fake remembers of earlier answers.
//!
//! Pattern: Value Object - one remembered answer and the instant it was fetched.

use fs_kernel_types::Utc;
use std::time::Duration;

use crate::Fetched;

/// An answer in the fake's cache.
#[derive(Clone, Debug)]
pub(super) struct Remembered {
    pub fetched: Fetched,
    pub at: Utc,
}

impl Remembered {
    /// The time since the answer was fetched.
    pub(super) fn age(&self, now: Utc) -> Duration {
        let ms = now.millis().saturating_sub(self.at.millis());
        Duration::from_millis(u64::try_from(ms).unwrap_or(0))
    }
}
