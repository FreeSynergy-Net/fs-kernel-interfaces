//! `FakeBlobs`: a blob root of ONE owner per handle over a shared vault (several handles = several owners), with switchable defects.
//!
//! Pattern: Fake (a real, small implementation of the traits; faults are switchable for the mutant tests).
//!
//! The vault keeps bytes per (owner, checksum): the same bytes of two owners are two copies (never dedup across owners).

use crate::error::{Error, Result};
use crate::ids::EntryId;
use fs_kernel_types::{BasicValue, FileRef, PersonRef};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::{Arc, Mutex};

/// A defect of the blob lifecycle that the kit rows must catch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobFault {
    /// `delete_blob` answers `Dropped` and keeps the bytes.
    KeepsBytes,
    /// A second `delete_blob` of the same reference fails with a backend error instead of answering like an unknown reference.
    SecondDeleteFails,
    /// A reference that exists for someone else is answered `Forbidden` (the answer tells that the bytes exist).
    ForeignForbidden,
    /// `delete_blob` removes the copies of EVERY owner of the same bytes.
    DeletesAllOwners,
    /// `open_by_ref` hands out a blob whose range read ignores its offset.
    BadRange,
}

/// The rules of `run_blob_lifecycle` of which at least one must fail when `fault` is switched on.
#[must_use]
pub fn blob_rules_for(fault: BlobFault) -> &'static [&'static str] {
    match fault {
        BlobFault::KeepsBytes => &["blob.delete.gone"],
        BlobFault::SecondDeleteFails => &["blob.delete.twice"],
        BlobFault::ForeignForbidden => &["blob.delete.foreign-is-unknown"],
        BlobFault::DeletesAllOwners => &["blob.delete.other-copy-survives"],
        BlobFault::BadRange => &["blob.by-ref.range"],
    }
}

/// (owner, checksum as hex): the key of one copy.
pub(super) type CopyKey = (String, String);

/// The shared vault: the copies and the references that were dropped once (for the "second delete" mutant).
#[derive(Default)]
pub(super) struct Vault {
    pub copies: BTreeMap<CopyKey, Vec<u8>>,
    pub dropped: Vec<CopyKey>,
}

/// A blob root of one owner (the asker); `as_person` gives another owner on the same vault.
#[derive(Clone)]
pub struct FakeBlobs {
    pub(super) vault: Arc<Mutex<Vault>>,
    pub(super) asker: PersonRef,
    pub(super) fault: Option<BlobFault>,
}

/// The checksum of a reference as hex text.
pub(super) fn hex_of(file: &FileRef) -> String {
    file.sha256.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

impl FakeBlobs {
    /// An empty vault seen by `asker`.
    #[must_use]
    pub fn new(asker: &PersonRef) -> Self {
        Self {
            vault: Arc::default(),
            asker: asker.clone(),
            fault: None,
        }
    }

    /// The same vault seen by another owner.
    #[must_use]
    pub fn as_person(&self, who: &PersonRef) -> Self {
        Self {
            vault: Arc::clone(&self.vault),
            asker: who.clone(),
            fault: self.fault,
        }
    }

    /// Switch a defect on (mutant).
    #[must_use]
    pub fn with_fault(mut self, fault: BlobFault) -> Self {
        self.fault = Some(fault);
        self
    }

    pub(super) fn owner_key(&self) -> String {
        self.asker.id.canonical()
    }

    pub(super) fn vault(&self) -> Result<std::sync::MutexGuard<'_, Vault>> {
        self.vault
            .lock()
            .map_err(|_| Error::BackendFailed("lock".into()))
    }

    /// The bytes of the asker's own copy, if any.
    pub(super) fn own_bytes(&self, file: &FileRef) -> Result<Vec<u8>> {
        let key = (self.owner_key(), hex_of(file));
        let held = self.vault()?.copies.get(&key).cloned();
        held.ok_or(Error::NotFound(EntryId(key.1)))
    }

    /// Remove the asker's own copy (or, as a mutant, every owner's).
    pub(super) fn drop_copy(&self, file: &FileRef) -> Result<()> {
        let key = (self.owner_key(), hex_of(file));
        let mut v = self.vault()?;
        let held = v.copies.contains_key(&key);
        let elsewhere = v.copies.keys().any(|(_, h)| *h == key.1);
        if !held {
            let again = v.dropped.contains(&key);
            return match self.fault {
                Some(BlobFault::SecondDeleteFails) if again => {
                    Err(Error::BackendFailed("already dropped".into()))
                }
                Some(BlobFault::ForeignForbidden) if elsewhere => Err(Error::Forbidden {
                    capability: "storage.delete_blob".into(),
                }),
                Some(BlobFault::DeletesAllOwners) => {
                    v.copies.retain(|(_, h), _| *h != key.1);
                    Ok(())
                }
                _ => Err(Error::NotFound(EntryId(key.1))),
            };
        }
        match self.fault {
            Some(BlobFault::KeepsBytes) => {}
            Some(BlobFault::DeletesAllOwners) => v.copies.retain(|(_, h), _| *h != key.1),
            _ => {
                v.copies.remove(&key);
            }
        }
        v.dropped.push(key);
        Ok(())
    }
}
