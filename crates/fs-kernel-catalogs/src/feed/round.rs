//! One full read of a feed.
//!
//! Pattern: Value Object - what changed since the last good round, and what was shown on the way.

use super::ImportNotice;
use crate::Delta;

/// Pattern: Value Object - the result of one scan: the [`Delta`] since the last good round and the notices.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeedRound {
    /// What changed.
    pub delta: Delta,
    /// What was shown.
    pub notices: Vec<ImportNotice>,
}

impl FeedRound {
    /// A round of this change and these notices.
    #[must_use]
    pub fn new(delta: Delta, notices: Vec<ImportNotice>) -> Self {
        Self { delta, notices }
    }
}
