//! The trait `StorageProvider` (ADR 0070): core `capabilities`, `roots`, `list`, `stat`, `open`; the rest `Unsupported`.
//!
//! Pattern: Repository (trait) with Null Object (not overridden methods answer `Unsupported`, as in ADR 0045).

use crate::blob_store::BlobOpts;
use crate::caps::StorageCaps;
use crate::ctl::{Blob, ByteSource, Ctl};
use crate::entry::{
    Change, ChangeSet, Delete, Entry, Kind, OnConflict, PageReq, ProviderState, Root, Token,
    WriteOpts,
};
use crate::entry_name::EntryName;
use crate::error::{Error, Result};
use crate::facts::StorageFacts;
use crate::generator_name::GeneratorName;
use crate::ids::{EntryId, split_path};
use crate::place::{Parent, Place};
use crate::revision::Revision;
use async_trait::async_trait;
use fs_kernel_types::{FileRef, Page};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The "not possible" of a method that is not overridden.
///
/// # Errors
/// Always `Error::Unsupported`.
pub fn not_possible<T>(capability: &str) -> Result<T> {
    Err(Error::Unsupported {
        capability: capability.to_owned(),
    })
}

/// Receiver of pushed changes (`watch`).
pub type Listener = Arc<dyn Fn(Change) + Send + Sync>;

/// A running `watch`; cancel or drop ends it.
#[derive(Clone, Debug, Default)]
pub struct Subscription {
    ended: Arc<AtomicBool>,
}

impl Subscription {
    /// A new running subscription.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// End it (the receiver must then ask again and read anew).
    pub fn end(&self) {
        self.ended.store(true, Ordering::SeqCst);
    }
    /// Whether it ended.
    #[must_use]
    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }
}

/// Pattern: Repository (Null Object) - One tree of everything the asker may reach. Who asks is a property of the provider (the person on whose behalf it
/// is called), never a parameter; every call checks the rights of that person (ADR 0050, 0029), never with service
/// rights. The body of a `write` comes as a chunked `ByteSource`, the bytes of a file go out through `Blob::read(offset, length)`.
#[async_trait]
pub trait StorageProvider: Send + Sync {
    /// What the provider can do.
    fn capabilities(&self) -> StorageCaps;
    /// State: ready, needs login, offline, read-only.
    fn state(&self) -> ProviderState {
        ProviderState::Ready
    }
    /// "My files", one folder per group the asker belongs to, and the trash.
    async fn roots(&self) -> Result<Vec<Root>>;
    /// One level below `at`, paged. A link is never followed (`LinkNotFollowed`).
    async fn list(&self, at: &EntryId, page: PageReq) -> Result<Page<Entry>>;
    /// One entry.
    async fn stat(&self, id: &EntryId) -> Result<Entry>;
    /// The bytes of a file, readable by range. A link or folder is refused.
    async fn open(&self, id: &EntryId, ctl: &Ctl) -> Result<Box<dyn Blob>>;

    /// Write a file below `at`. Never replaces; see `OnConflict`.
    async fn write(
        &self,
        _at: &EntryId,
        _name: &EntryName,
        _src: &mut dyn ByteSource,
        _o: WriteOpts,
        _ctl: &Ctl,
    ) -> Result<Entry> {
        not_possible("storage.write")
    }
    /// Replace the content of the file `id` by what `src` delivers, only if its revision is still `expect` (ADR 0070, addendum 2026-12-23:
    /// an edit by id, not a name conflict; the name, the id and the place stay). `expect` is the revision the asker read: the `etag` of the
    /// entry, an opaque provider string (typed `Revision`) that changes with every change of the content; the provider may use a hash, a counter or its own etag, and a caller reads no meaning into it. Under one lock or compare-and-swap the provider compares the CURRENT revision with `expect`; two calls with the same
    /// `expect` have exactly one winner, the other gets `RevisionConflict` with the revision that is current now. The new bytes are
    /// staged first and become visible in one step (a refused, failed or cancelled call changes nothing: bytes and revision stay). The
    /// answer is the entry with its new revision. Only a file is replaced: a link is refused with `LinkNotFollowed` (never followed), a folder with `Invalid`. Checks the right to write first, as `write` does. Not overridden = `Unsupported`, so existing providers stay
    /// as they are; `StorageCaps::replace` says whether it works.
    ///
    /// # Errors
    /// `Unsupported`; `Forbidden`; `NotFound`; `RevisionConflict { current }` when the revision differs; `LinkNotFollowed` for a link; `Invalid` for a folder;
    /// `TooLarge`; `Cancelled`; the source's own error.
    async fn replace(
        &self,
        _id: &EntryId,
        _expect: &Revision,
        _src: &mut dyn ByteSource,
        _ctl: &Ctl,
    ) -> Result<Entry> {
        not_possible("storage.replace")
    }
    /// Create a folder below `at` (links come only from an import; there is no parameter for a link target).
    async fn create(
        &self,
        _at: &EntryId,
        _name: &EntryName,
        _kind: Kind,
        _on: OnConflict,
    ) -> Result<Entry> {
        not_possible("storage.create")
    }
    /// Rename.
    async fn rename(&self, _id: &EntryId, _name: &EntryName, _on: OnConflict) -> Result<Entry> {
        not_possible("storage.rename")
    }
    /// Move below another folder.
    async fn move_to(&self, _id: &EntryId, _to: &EntryId, _on: OnConflict) -> Result<Entry> {
        not_possible("storage.move")
    }
    /// What `id` hangs below (a folder, or the root it tops); an entry the asker may not see answers like a missing one.
    async fn parent_of(&self, _id: &EntryId) -> Result<Parent> {
        not_possible("storage.parent-of")
    }
    /// Whether `id` is live or in the trash; an entry the asker may not see answers like a missing one.
    async fn place_of(&self, _id: &EntryId) -> Result<Place> {
        not_possible("storage.place-of")
    }
    /// Copy (a link is copied as a link, a folder with its content).
    async fn copy_to(
        &self,
        _id: &EntryId,
        _to: &EntryId,
        _on: OnConflict,
        _ctl: &Ctl,
    ) -> Result<Entry> {
        not_possible("storage.copy")
    }
    /// Into the trash or gone for good.
    async fn delete(&self, _id: &EntryId, _how: Delete) -> Result<()> {
        not_possible("storage.trash")
    }
    /// Out of the trash, to its old place or to `to`.
    async fn restore(
        &self,
        _id: &EntryId,
        _to: Option<&EntryId>,
        _on: OnConflict,
    ) -> Result<Entry> {
        not_possible("storage.restore")
    }
    /// Push changes below `at`.
    async fn watch(&self, _at: &EntryId, _l: Listener) -> Result<Subscription> {
        not_possible("storage.watch")
    }
    /// Everything of one generator (AS2 `generator`, e.g. `capture`) the asker may read, wherever it lies: a gallery is
    /// this scope, not a folder. Paged, newest first.
    async fn scope(&self, _generator: &GeneratorName, _page: PageReq) -> Result<Page<Entry>> {
        not_possible("storage.scope")
    }
    /// Delta since a token (`None` = from now). Entries of kind `Viewed` change nothing (they only tell the owner who looked);
    /// a client that mirrors the tree skips them.
    async fn changes(&self, _since: Option<&Token>) -> Result<ChangeSet> {
        not_possible("storage.delta")
    }

    /// The facts of a file by its reference, without a path: size, media type, the [`FileRef`] and the owner (0.7.1,
    /// additive; for picture, map offline regions, sound). Only a file the asker may see answers; what the asker may
    /// not see is `NotFound`, never `Forbidden` (the answer must not tell that the bytes exist). Several live files
    /// can share one reference (two owners with the same bytes, or the asker's own copy and one shared with them), so the
    /// choice is fixed: the asker's OWN file first; otherwise the visible file with the smallest [`EntryId`] (ascending
    /// order of its text), so the same asker gets the same answer on every call whatever the order of insertion. Never a
    /// file the asker may not see: unseen is `NotFound`, exactly as a missing file. The owner in the answer is the owner
    /// of the ENTRY found, not of the bytes: no caller takes the owner of a new record from it (that comes from the
    /// caller's context at the door); the answer only proves that the file exists and is visible to the asker, and gives
    /// its size and type. Not overridden = `Unsupported` (the Null Object), so existing providers stay as they are.
    ///
    /// # Errors
    /// `Unsupported` when the provider does not answer by reference, `NotFound` when no file the asker may see has it.
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<StorageFacts> {
        not_possible("storage.stat_by_ref")
    }

    /// The bytes of a file by its reference, without a path (additive; the other half of [`stat_by_ref`](Self::stat_by_ref), for the
    /// files module). The same rules: only a file the asker may see answers, the asker's OWN file first, otherwise the visible file with
    /// the smallest [`EntryId`]; what the asker may not see is `NotFound`, exactly as a missing file (never `Forbidden`: the answer must
    /// not tell that the bytes exist). The provider checks the sha256 of the bytes against `file` while reading, as `open` does, and a
    /// reader may not use bytes before the last chunk has been verified. A root that serves more than one person answers `Unsupported`
    /// (also for [`stat_by_ref`](Self::stat_by_ref) and [`store_blob`](Self::store_blob)): a reference has no single asker there. Not
    /// overridden = `Unsupported`, so existing providers stay as they are.
    ///
    /// # Errors
    /// `Unsupported` when the provider does not open by reference, `NotFound` when no file the asker may see has it, `BackendFailed`
    /// on a checksum mismatch while reading.
    async fn open_by_ref(&self, _file: &FileRef, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        not_possible("storage.open_by_ref")
    }

    /// Store bytes by CONTENT, in the asker's own hidden space (additive; the one way in for the files module, never a path): the provider
    /// reads `src` in chunks, hashes as the bytes arrive (the caller never says the hash), counts them against `opts.max_bytes` and the
    /// time limits, stages inside its own root, and renames atomically only when the hash and the limit hold. Bytes the asker already has
    /// are not stored twice and the answer is the SAME facts (no "already had" signal; never dedup across owners). The type is sniffed from
    /// the bytes and a picture's size read from its header (`StorageFacts::image`), both kept with the blob in the same step. A source that
    /// fails, stalls or lies leaves no file. The blob is found again by [`stat_by_ref`](Self::stat_by_ref) and
    /// [`open_by_ref`](Self::open_by_ref), only for the asker. Not overridden = `Unsupported`.
    ///
    /// # Errors
    /// `Unsupported`; `TooLarge` for a size over the limit (`opts.declared`, checked before the first read, or counted); the source's own error; `Cancelled`.
    async fn store_blob(
        &self,
        _src: &mut dyn ByteSource,
        _opts: &BlobOpts,
        _ctl: &Ctl,
    ) -> Result<StorageFacts> {
        not_possible("storage.store_blob")
    }

    /// Walk a display path below `root` by `list`: see [`resolve_by_list`].
    ///
    /// # Errors
    /// `InvalidName`, `NotFound`, `LinkNotFollowed`, or what `list` and `stat` answer.
    async fn resolve_path(&self, root: &EntryId, path: &str) -> Result<Entry> {
        resolve_by_list(self, root, path).await
    }
}

/// Walk a display path below `root` by `list`. Every segment is checked first (`..`, `/`, control characters are
/// refused, never interpreted); a link in the middle stops the walk with `LinkNotFollowed`.
///
/// # Errors
/// `InvalidName`, `NotFound`, `LinkNotFollowed`, or what `list` and `stat` answer.
pub async fn resolve_by_list<P: StorageProvider + ?Sized>(
    p: &P,
    root: &EntryId,
    path: &str,
) -> Result<Entry> {
    let parts = split_path(path)?;
    let mut cur = p.stat(root).await?;
    for part in parts {
        match cur.kind {
            Kind::Link => return Err(Error::LinkNotFollowed(cur.id)),
            Kind::Folder => {}
            _ => return Err(Error::NotAFolder(cur.id)),
        }
        let mut req = PageReq::first(100);
        let found = loop {
            let page = p.list(&cur.id, req.clone()).await?;
            if let Some(e) = page.items.into_iter().find(|e| e.name == part) {
                break Some(e);
            }
            match page.next {
                Some(c) => req.cursor = Some(c),
                None => break None,
            }
        };
        cur = found.ok_or_else(|| Error::NotFound(EntryId(part.to_owned())))?;
    }
    Ok(cur)
}
