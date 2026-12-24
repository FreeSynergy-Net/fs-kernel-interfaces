//! What the caller remembers outside the store.
//!
//! Pattern: Value Object - the highest state ever seen, kept OUTSIDE the store it guards.

use fs_kernel_types::Revision;

use super::{GuardRegistry, RegistryError};

/// Pattern: Value Object - the high-water mark: the highest revision and the highest count of bound guards the caller has seen. It is
/// kept OUTSIDE the store (a rollback or a deleted row inside the store cannot lower it). A registry below the mark is unreadable
/// and refuses. Named limit: a mark file wiped together with the store looks like a first start (closed by the vault anchor, card).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighWaterMark {
    revision: Revision,
    count: u64,
}

impl HighWaterMark {
    /// A store that never had guards: revision 0, count 0.
    #[must_use]
    pub fn never() -> Self {
        Self {
            revision: Revision::read(0),
            count: 0,
        }
    }

    /// The mark `revision` and `count`.
    #[must_use]
    pub fn new(revision: Revision, count: u64) -> Self {
        Self { revision, count }
    }

    /// The highest revision seen.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// The highest count of bound guards seen.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.count
    }

    /// This mark raised to `revision` and `count` where those are higher; never lowered.
    #[must_use]
    pub fn raised(self, revision: Revision, count: u64) -> Self {
        Self {
            revision: self.revision.max(revision),
            count: self.count.max(count),
        }
    }

    /// The mark after reading `registry` now: for the caller to keep outside the store.
    ///
    /// # Errors
    /// [`RegistryError`] of the reads.
    pub fn read_from(self, registry: &dyn GuardRegistry) -> Result<Self, RegistryError> {
        let rev = registry.revision()?;
        Ok(self.raised(rev, registry.bound_count(rev)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_only_ever_raised() {
        let mark = HighWaterMark::new(Revision::read(5), 3);
        let same = mark.raised(Revision::read(2), 1);
        assert_eq!((same.revision(), same.count()), (Revision::read(5), 3));
        let up = mark.raised(Revision::read(9), 4);
        assert_eq!((up.revision(), up.count()), (Revision::read(9), 4));
        assert_eq!(HighWaterMark::never().count(), 0);
    }
}
