//! The trait `PersonLookup`.
//!
//! Pattern: Role Interface – the part of the directory a consumer needs.

use super::{AddressMatch, DisplayExcerpt};
use crate::person_directory_v1::{ContactAddress, PersonRef, ProposeEntry, Result};
use async_trait::async_trait;

/// Pattern: Role Interface – the part of the directory a consumer needs.
///
/// Three questions: who has this address, enter an unknown one as `Proposed`, and what to show for a person.
/// Rights stay with the person door of the directory behind it; this trait decides nothing about them.
#[async_trait]
pub trait PersonLookup: Send + Sync {
    /// Who has this address. Never picks among several: see [`AddressMatch::Ambiguous`].
    async fn find_by_address(&self, address: &ContactAddress) -> Result<AddressMatch>;

    /// Enter an unknown person as `Proposed` (never a free name in the consumer). A known address returns the
    /// existing reference and creates nothing; an address that more than one entry has is refused with
    /// `Error::AmbiguousAddress` (nothing is picked, nothing is created).
    async fn propose(&self, entry: &ProposeEntry) -> Result<PersonRef>;

    /// The name and second line to show now (current, not frozen); `None` when the directory has nothing to show
    /// (unknown, deleted or no longer shared).
    async fn display(&self, person: &PersonRef) -> Result<Option<DisplayExcerpt>>;
}
