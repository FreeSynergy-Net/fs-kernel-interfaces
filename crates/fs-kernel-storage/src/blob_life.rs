//! The missing half of the blob contract: letting go of a blob stored by content (`BlobLifecycle::delete_blob`).
//!
//! Pattern: Extension trait (an additive sub-trait of `StorageProvider`) with Null Object (not overridden = `Unsupported`, as in ADR 0045).

use crate::ctl::Ctl;
use crate::error::Result;
use crate::provider::{StorageProvider, not_possible};
use async_trait::async_trait;
use fs_kernel_types::FileRef;

/// Pattern: Value Object (closed set) - What `delete_blob` did for the asker. The only success is that the asker's own copy is gone;
/// everything else (a reference nobody stored, one of someone else, one already dropped) is the error `NotFound`, the same for all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlobDrop {
    /// The asker's own copy was removed. Other owners' copies of the same bytes are untouched.
    Dropped,
}

/// Pattern: Extension trait (Null Object default) - The end of a blob's life: remove the asker's own copy of bytes that `store_blob` stored.
///
/// Rules (advisors Advisor1 and Advisor3): the scope is ONE owner per provider root, so a root that serves more than one person answers
/// `Unsupported` (as `store_blob` and `stat_by_ref` do). A reference the asker never stored, one that belongs to someone else and one
/// already dropped are all `NotFound`, never `Forbidden`: the answer must not tell that the bytes exist for someone else. Deleting is
/// idempotent (the second call answers like an unknown reference, never another error). The provider keeps no reference count that a
/// caller can read, and never touches another owner's copy of the same content (storage by content dedups per owner only).
/// Not overridden = `Unsupported`, so adding the method is a patch.
#[async_trait]
pub trait BlobLifecycle: StorageProvider {
    /// Remove the asker's own copy of the blob `file`; afterwards `stat_by_ref` and `open_by_ref` answer `NotFound` for the asker.
    ///
    /// # Errors
    /// `Unsupported` when the provider does not drop blobs, `NotFound` when the asker has no such blob (unknown, foreign or already
    /// dropped: one answer), `Cancelled` when `ctl` says so.
    async fn delete_blob(&self, _file: &FileRef, _ctl: &Ctl) -> Result<BlobDrop> {
        not_possible("storage.delete_blob")
    }
}
