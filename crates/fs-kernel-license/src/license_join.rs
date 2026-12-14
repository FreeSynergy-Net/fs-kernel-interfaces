//! Licenses joined into one export license.
//!
//! Pattern: Specification (policy containment, the join) - what an export may be is bounded by every source.

use fs_kernel_decision::Ruling;

use crate::branch::Branch;
use crate::{Conflict, License};

impl License {
    /// This license and `other` applying together (the sources of one export): every duty and prohibition of both, an
    /// action only where both allow it. Not-yet when either has an `OR` with no recorded choice; a conflict when the
    /// join allows nothing although a part allows something.
    pub fn combine(&self, other: &Self) -> Ruling<Self, Conflict> {
        let (mine, theirs) = match (self.export_branch(), other.export_branch()) {
            (Ok(mine), Ok(theirs)) => (mine, theirs),
            (Err(pending), Ok(_)) | (Ok(_), Err(pending)) => return Ruling::NotYet(pending),
            (Err(one), Err(two)) => return Ruling::NotYet(one.and(two)),
        };
        let joint = mine.and(&theirs);
        let someone_allows =
            !mine.policy().permissions().is_empty() || !theirs.policy().permissions().is_empty();
        if joint.policy().permissions().is_empty() && someone_allows {
            return Ruling::No(Conflict);
        }
        Ruling::Yes(Self::combined(joint))
    }

    /// The license an export of data from all of `sources` can have: their join. No source: no say.
    pub fn proposed_export(sources: &[Self]) -> Ruling<Self, Conflict> {
        let Some((first, rest)) = sources.split_first() else {
            return Ruling::Nothing;
        };
        let mut joined = match first.export_branch() {
            Ok(branch) => Self::combined(branch),
            Err(pending) => return Ruling::NotYet(pending),
        };
        for next in rest {
            joined = match joined.combine(next) {
                Ruling::Yes(license) => license,
                other => return other,
            };
        }
        Ruling::Yes(joined)
    }

    /// The branch an export reads: the answering one with the policy of what passed-on overrides add.
    fn export_branch(&self) -> Result<Branch, fs_kernel_decision::Pending> {
        let policy = self.export_policy()?;
        let leaves = self.answering()?.leaves().to_vec();
        Ok(Branch::with_policy(leaves, policy))
    }
}
