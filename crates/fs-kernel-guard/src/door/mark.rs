//! What the caller remembers outside the store.
//!
//! Pattern: Value Object - the exact state of the guard set, kept OUTSIDE the store it guards.

use fs_kernel_signing::Digest;
use fs_kernel_types::Revision;

use super::guard_set_digest;

/// Pattern: Value Object - the mark: the revision, the count of bound guards and the digest of the bound guard set, together. It is
/// kept OUTSIDE the store, and ONLY the human-only command that changes the guards writes it, in the same act as the change. The
/// evaluator passes only when the registry's (revision, count, digest) EQUALS the mark: a lower revision (rollback), a higher
/// one the command did not write, another count (a silent delete) or another digest (a swap at the same count) all read as
/// unreadable and refuse. No loader adopts a mark from the store.
///
/// Named limit: while the mark lives in a file next to the store, a store and a mark rewritten together look like a first start
/// (closed by the vault anchor before V1, card).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighWaterMark {
    revision: Revision,
    count: u64,
    digest: Digest,
}

impl HighWaterMark {
    /// A store that never had guards: revision 0, count 0, the digest of the empty set.
    #[must_use]
    pub fn never() -> Self {
        Self::new(Revision::read(0), 0, guard_set_digest(&[]))
    }

    /// The mark of a state; written by the human-only command together with its change, nowhere else.
    #[must_use]
    pub fn new(revision: Revision, count: u64, digest: Digest) -> Self {
        Self {
            revision,
            count,
            digest,
        }
    }

    /// The revision.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// The count of bound guards at that revision.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.count
    }

    /// The digest of the bound guard set at that revision.
    #[must_use]
    pub fn digest(&self) -> &Digest {
        &self.digest
    }

    /// Whether the store's state EQUALS this mark; anything else is unreadable and refuses.
    #[must_use]
    pub fn holds(&self, revision: Revision, count: u64, digest: &Digest) -> bool {
        self.revision == revision && self.count == count && &self.digest == digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_equal_state_holds() {
        let digest = guard_set_digest(&[]);
        let mark = HighWaterMark::new(Revision::read(5), 3, digest.clone());
        assert!(mark.holds(Revision::read(5), 3, &digest));
        assert!(!mark.holds(Revision::read(4), 3, &digest));
        assert!(!mark.holds(Revision::read(6), 3, &digest));
        assert!(!mark.holds(Revision::read(5), 2, &digest));
        let other = Digest::of(b"other");
        assert!(!mark.holds(Revision::read(5), 3, &other));
        assert_eq!(HighWaterMark::never().count(), 0);
    }
}
