//! What a feed shows about a round.
//!
//! Pattern: Value Object - the visible events of a round, never silent.

use fs_kernel_decision::ReasonCode;

use super::PlaceName;
use crate::EntryId;

/// Whether an object of the place was there before a refusal.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptLastGood {
    /// There was a good object; it stays as it was (never half loaded).
    Kept,
    /// There was none before; nothing is loaded.
    NothingBefore,
}

/// Pattern: Value Object - one visible event of a round of a feed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportNotice {
    /// An invalid file; the last good object stays.
    Refused {
        /// The file.
        place: PlaceName,
        /// Why (a code of the reader, data of the kind; a floor code of this crate).
        code: ReasonCode,
        /// Whether a last good object stays.
        kept: KeptLastGood,
    },
    /// A deleted file; the object is removed AND this event is shown.
    Removed {
        /// The file.
        place: PlaceName,
        /// The object that went with it.
        entry: EntryId,
    },
    /// Refused because it would widen a right (a feed attached to a kind that grants).
    Widening {
        /// The place that was refused.
        place: PlaceName,
    },
}
