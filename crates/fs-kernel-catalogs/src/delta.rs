//! Pattern: Value object – the difference between two catalogs of one kind.

use crate::EntryId;

/// What `other` has that `self` has not, seen from `self` (see [`Catalog::compare`](crate::Catalog::compare)).
/// The same value answers "what is new at the source", "what did this import change" and "what is declared but not there".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Delta {
    /// In `other` only.
    pub added: Vec<EntryId>,
    /// In `self` only.
    pub removed: Vec<EntryId>,
    /// In both, with another [`Entry::revision`](crate::Entry::revision).
    pub changed: Vec<EntryId>,
}

impl Delta {
    /// True when the two catalogs describe the same things in the same revision.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}
