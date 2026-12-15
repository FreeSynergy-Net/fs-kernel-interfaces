//! Who listens to a feed.
//!
//! Pattern: Observer - the registry or catalog of the kind tells itself what a round brought.

use super::FeedRound;

/// Pattern: Observer - implemented by the registry/catalog of the kind: it applies the [`Delta`](crate::Delta) through
/// its OWN [`Exchange`](crate::Exchange); validation stays in the kind's reader, never in the feed.
pub trait FeedSink: Send + Sync {
    /// One round happened.
    fn round(&self, round: FeedRound);
}
