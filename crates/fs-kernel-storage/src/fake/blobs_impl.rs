//! `impl StorageProvider` and `impl BlobLifecycle for FakeBlobs`: store by content, read by reference, drop.
//!
//! Pattern: Adapter (thin; the vault logic is in `blobs.rs`).

use super::blobs::{BlobFault, FakeBlobs, hex_of};
use super::digest::make_ref;
use super::read::MemBlob;
use crate::blob_life::{BlobDrop, BlobLifecycle};
use crate::blob_store::BlobOpts;
use crate::caps::StorageCaps;
use crate::ctl::{Blob, ByteSource, Ctl};
use crate::entry::{Entry, Kind, PageReq, Root};
use crate::error::{Error, Result};
use crate::facts::{ByteCount, StorageFacts};
use crate::ids::EntryId;
use crate::provider::StorageProvider;
use async_trait::async_trait;
use fs_kernel_types::{FileRef, Page};

/// The media type the fake gives every blob (it does not sniff).
const MEDIA: &str = "application/octet-stream";
const CHUNK: usize = 4096;

impl FakeBlobs {
    fn facts_of(&self, bytes: &[u8]) -> StorageFacts {
        StorageFacts::new(
            make_ref(bytes, MEDIA),
            ByteCount::new(bytes.len() as u64),
            fs_kernel_types::MediaType(MEDIA.to_owned()),
            self.asker.clone(),
        )
    }
}

#[async_trait]
impl StorageProvider for FakeBlobs {
    fn capabilities(&self) -> StorageCaps {
        StorageCaps::none()
    }
    async fn roots(&self) -> Result<Vec<Root>> {
        Ok(Vec::new())
    }
    async fn list(&self, at: &EntryId, _page: PageReq) -> Result<Page<Entry>> {
        Err(Error::NotFound(at.clone()))
    }
    async fn stat(&self, id: &EntryId) -> Result<Entry> {
        Err(Error::NotFound(id.clone()))
    }
    async fn open(&self, id: &EntryId, _ctl: &Ctl) -> Result<Box<dyn Blob>> {
        Err(Error::NotFound(id.clone()))
    }
    async fn stat_by_ref(&self, file: &FileRef) -> Result<StorageFacts> {
        Ok(self.facts_of(&self.own_bytes(file)?))
    }
    async fn open_by_ref(&self, file: &FileRef, ctl: &Ctl) -> Result<Box<dyn Blob>> {
        ctl.check()?;
        let bytes = self.own_bytes(file)?;
        let facts = self.facts_of(&bytes);
        let entry = Entry {
            id: EntryId(hex_of(file)),
            name: hex_of(file),
            kind: Kind::File,
            size: Some(facts.size().get()),
            modified: None,
            media_type: Some(facts.media_type().clone()),
            file_ref: Some(facts.file_ref().clone()),
            owner: self.asker.clone(),
            etag: None,
            link_target: None,
            generator: None,
        };
        let mut blob = MemBlob::new(entry, bytes);
        blob.bad_range = self.fault == Some(BlobFault::BadRange);
        Ok(Box::new(blob))
    }
    async fn store_blob(
        &self,
        src: &mut dyn ByteSource,
        opts: &BlobOpts,
        ctl: &Ctl,
    ) -> Result<StorageFacts> {
        if opts.declared.is_some_and(|d| d > opts.max_bytes) {
            return Err(Error::TooLarge);
        }
        let mut bytes = Vec::new();
        loop {
            ctl.check()?;
            let chunk = src.next(CHUNK).await?;
            if chunk.is_empty() {
                break;
            }
            if (bytes.len() + chunk.len()) as u64 > opts.max_bytes.get() {
                return Err(Error::TooLarge);
            }
            bytes.extend_from_slice(&chunk);
        }
        let facts = self.facts_of(&bytes);
        let key = (self.owner_key(), hex_of(facts.file_ref()));
        self.vault()?.copies.insert(key, bytes);
        Ok(facts)
    }
}

#[async_trait]
impl BlobLifecycle for FakeBlobs {
    async fn delete_blob(&self, file: &FileRef, ctl: &Ctl) -> Result<BlobDrop> {
        ctl.check()?;
        self.drop_copy(file).map(|()| BlobDrop::Dropped)
    }
}
