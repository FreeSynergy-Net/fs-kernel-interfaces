//! `impl StorageProvider for FakeStorage`: locks the world, builds the `Actor`, calls the world's methods.
//!
//! Pattern: Adapter (thin; the logic is in `read.rs` and `write.rs`).

use super::access::Actor;
use super::read::MemBlob;
use super::state::{FakeStorage, Fault};
use crate::blob_life::BlobLifecycle;
use crate::caps::StorageCaps;
use crate::ctl::{Blob, ByteSource, Ctl};
use crate::entry::{ChangeSet, Delete, Entry, Kind, OnConflict, PageReq, Root, Token, WriteOpts};
use crate::entry_name::EntryName;
use crate::error::{Error, Result};
use crate::facts::StorageFacts;
use crate::generator_name::GeneratorName;
use crate::ids::EntryId;
use crate::place::{Parent, Place};
use crate::provider::StorageProvider;
use crate::revision::Revision;
use async_trait::async_trait;
use fs_kernel_types::{FileRef, Page};

/// Chunk size of a write body and the limit of the fake.
const CHUNK: usize = 4096;
const MAX_BYTES: usize = 16 << 20;

impl FakeStorage {
    /// The whole body of a write or replace, in chunks; the limit and the cancel are checked while it arrives.
    async fn read_body(&self, src: &mut dyn ByteSource, ctl: &Ctl) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        loop {
            if self.fault != Some(Fault::NoCancel) {
                ctl.check()?;
            }
            let chunk = src.next(CHUNK).await?;
            if chunk.is_empty() {
                return Ok(bytes);
            }
            if bytes.len() + chunk.len() > MAX_BYTES {
                return Err(Error::TooLarge);
            }
            bytes.extend_from_slice(&chunk);
        }
    }

    fn run<T>(&self, f: impl FnOnce(&mut super::state::World, &Actor) -> Result<T>) -> Result<T> {
        let a = Actor {
            who: &self.asker,
            fault: self.fault,
        };
        let mut w = self
            .world
            .lock()
            .map_err(|_| Error::BackendFailed("lock".into()))?;
        f(&mut w, &a)
    }
}

#[async_trait]
impl StorageProvider for FakeStorage {
    fn capabilities(&self) -> StorageCaps {
        StorageCaps::none()
            .with_create(true)
            .with_write(true)
            .with_rename(true)
            .with_move_to(true)
            .with_copy(self.fault != Some(Fault::CapsLie))
            .with_trash(true)
            .with_restore(true)
            .with_range(true)
            .with_watch(false)
            .with_delta_since(true)
            .with_scope(true)
            .with_replace(true)
    }
    async fn roots(&self) -> Result<Vec<Root>> {
        self.run(|w, a| Ok(w.roots_of(a)))
    }
    async fn list(&self, at: &EntryId, page: PageReq) -> Result<Page<Entry>> {
        self.run(|w, a| {
            w.list_of(a, at, &page)
                .map(|(items, next)| Page { items, next })
        })
    }
    async fn stat(&self, id: &EntryId) -> Result<Entry> {
        self.run(|w, a| w.stat_of(a, id))
    }
    async fn parent_of(&self, id: &EntryId) -> Result<Parent> {
        self.run(|w, a| w.parent_of_node(a, id))
    }
    async fn place_of(&self, id: &EntryId) -> Result<Place> {
        self.run(|w, a| w.place_of_node(a, id))
    }
    async fn stat_by_ref(&self, file: &FileRef) -> Result<StorageFacts> {
        self.run(|w, a| w.facts_of_ref(a, file, self.ref_mode))
    }
    async fn open_by_ref(&self, file: &FileRef, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        let id = self.run(|w, a| w.id_of_ref(a, file, self.ref_mode))?;
        self.open(&id, ctl).await
    }
    async fn open(&self, id: &EntryId, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        ctl.check()?;
        let (entry, data) = self.run(|w, a| {
            let r = w.open_of(a, id)?;
            w.log_operator_read(a, id);
            Ok(r)
        })?;
        let mut entry = entry;
        if self.fault == Some(Fault::BlobEntryWrong) {
            entry.name.push('x');
        }
        let mut b = MemBlob::new(entry, data);
        b.bad_range = self.fault == Some(Fault::BadRange);
        b.zero = self.fault == Some(Fault::ZeroRead);
        b.greedy = self.fault == Some(Fault::ReadsTooMuch);
        b.limit = if self.fault == Some(Fault::NoReadCap) {
            u64::MAX
        } else {
            self.read_limit
        };
        Ok(Box::new(b))
    }
    async fn write(
        &self,
        at: &EntryId,
        name: &EntryName,
        src: &mut dyn ByteSource,
        o: WriteOpts,
        ctl: &Ctl,
    ) -> Result<Entry> {
        if self.fault != Some(Fault::BodyBeforeRights) {
            self.run(|w, a| w.check_write_at(a, at))?;
        }
        let bytes = self.read_body(src, ctl).await?;
        self.run(|w, a| w.write_file(a, at, name.as_str(), &bytes, &o))
    }
    async fn replace(
        &self,
        id: &EntryId,
        expect: &Revision,
        src: &mut dyn ByteSource,
        ctl: &Ctl,
    ) -> Result<Entry> {
        self.run(|w, a| w.check_replace(a, id))?;
        let bytes = self.read_body(src, ctl).await?;
        self.run(|w, a| w.replace_file(a, id, expect, &bytes))
    }
    async fn create(
        &self,
        at: &EntryId,
        name: &EntryName,
        kind: Kind,
        on: OnConflict,
    ) -> Result<Entry> {
        self.run(|w, a| w.create_folder(a, at, name.as_str(), kind, on))
    }
    async fn rename(&self, id: &EntryId, name: &EntryName, on: OnConflict) -> Result<Entry> {
        self.run(|w, a| w.rename_node(a, id, name.as_str(), on))
    }
    async fn move_to(&self, id: &EntryId, to: &EntryId, on: OnConflict) -> Result<Entry> {
        self.run(|w, a| w.move_node(a, id, to, on))
    }
    async fn copy_to(
        &self,
        id: &EntryId,
        to: &EntryId,
        on: OnConflict,
        ctl: &Ctl,
    ) -> Result<Entry> {
        self.run(|w, a| w.copy_node(a, id, to, on, ctl))
    }
    async fn delete(&self, id: &EntryId, how: Delete) -> Result<()> {
        self.run(|w, a| w.delete_node(a, id, how))
    }
    async fn restore(&self, id: &EntryId, to: Option<&EntryId>, on: OnConflict) -> Result<Entry> {
        self.run(|w, a| w.restore_node(a, id, to, on))
    }
    async fn scope(&self, generator: &GeneratorName, page: PageReq) -> Result<Page<Entry>> {
        self.run(|w, a| {
            w.scope_of(a, generator, &page)
                .map(|(items, next)| Page { items, next })
        })
    }
    async fn resolve_path(&self, root: &EntryId, path: &str) -> Result<Entry> {
        if self.fault == Some(Fault::PathTraversal) {
            return self.run(|w, a| w.naive_path(a, root, path));
        }
        crate::provider::resolve_by_list(self, root, path).await
    }
    async fn changes(&self, since: Option<&Token>) -> Result<ChangeSet> {
        self.run(|w, a| w.changes_since(a, since))
    }
}

/// The sample world serves several people in one root, so it does not drop blobs: the default answer (`Unsupported`) stays.
impl BlobLifecycle for FakeStorage {}
