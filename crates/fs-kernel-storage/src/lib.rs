//! `fs-kernel-storage`: the contract `storage` (ADR 0070, addendum 23.11.2026): one tree of everything a person may reach.
//!
//! Pattern: Facade (one door for the trait, the value types, a fake with a sample tree and the conformance rules).
//!
//! One contract, no `_vN` (ADR 0045 addendum). It REPLACES `schema/files.capnp` (0 consumers, marked as replaced there).
//! `Entry.owner` is a [`PersonRef`] (a person or a group), `Entry.file_ref` is the [`FileRef`] of fs-kernel-types (sha256).
//! There is no own rights model: the provider decides per asker (the person on whose behalf it is called); the real
//! module resolves group owners at run time through the group contract (ADR 0095). An AI is never an owner.
//!
//! Reused instead of written here: `cap-std` (path confinement) and `infer` / `mime_guess` (file type) are for the
//! providers in `fs-modules-file`, not for this contract (it has no disk access).

pub mod blob_life;
pub mod blob_store;
pub mod caps;
#[cfg(feature = "fake")]
pub mod conformance;
pub mod ctl;
pub mod entry;
pub mod entry_name;
pub mod error;
pub mod facts;
#[cfg(feature = "fake")]
pub mod fake;
pub mod generator_name;
pub mod ids;
pub mod place;
pub mod provider;
pub mod revision;

pub use blob_life::{BlobDrop, BlobLifecycle};
pub use blob_store::{BlobOpts, ImageSize};
pub use caps::StorageCaps;
pub use ctl::{Blob, ByteSource, Ctl, MAX_READ, MemSource};
pub use entry::{
    Change, ChangeKind, ChangeSet, Delete, Entry, Kind, OnConflict, PageReq, ProviderState, Root,
    RootKind, Sort, Token, Usage, WriteOpts,
};
pub use entry_name::EntryName;
pub use error::{Error, NameProblem, Result, RevisionProblem};
pub use facts::{ByteCount, StorageFacts};
#[cfg(feature = "fake")]
pub use fake::{
    ALL_FAULTS, BlobFault, FakeBlobs, FakeLocal, FakeStorage, Fault, Sample, blob_rules_for,
    rules_for, sample,
};
pub use fs_kernel_types::{FileRef, MediaType, PersonArt, PersonRef};
pub use generator_name::GeneratorName;
pub use ids::{EntryId, split_path, validate_name};
pub use place::{Parent, Place};
pub use provider::{Listener, StorageProvider, Subscription, resolve_by_list};
pub use revision::{MAX_REVISION_BYTES, Revision};
