//! `replace` in the fake: the content of a file by its id against an expected revision (ADR 0070, addendum 2026-12-23).
//! The fake's revision is the sha256 of the content as lower-case hex (its own choice, `Entry::etag`); compare and swap happen
//! under the one lock.
//!
//! Pattern: Guard (rights, kind and revision are checked first, then one change; a refused call changes nothing).

use super::access::{Actor, Mode};
use super::digest::{make_ref, revision_of};
use super::state::{Fault, World};
use super::write::bad;
use crate::entry::{ChangeKind, Entry, Kind};
use crate::error::{Error, Result};
use crate::ids::EntryId;
use crate::revision::Revision;
use fs_kernel_types::BasicValue;

impl World {
    /// The right and the kind: what a replace needs before its body is read.
    pub(super) fn check_replace(&self, a: &Actor, id: &EntryId) -> Result<()> {
        let n = self.node_for(a, id, Mode::Write)?;
        if self.in_trash(id.as_str()) {
            return Err(bad("id", "trashed"));
        }
        if a.fault == Some(Fault::ReplaceAnyKind) {
            return Ok(());
        }
        match n.entry.kind {
            Kind::File => Ok(()),
            Kind::Link => Err(Error::LinkNotFollowed(id.clone())),
            _ => Err(bad("id", "not-a-file")),
        }
    }

    /// Swap the bytes if the revision is still `expect`.
    pub(super) fn replace_file(
        &mut self,
        a: &Actor,
        id: &EntryId,
        expect: &Revision,
        bytes: &[u8],
    ) -> Result<Entry> {
        self.check_replace(a, id)?;
        let Some(current) = self.nodes[id.as_str()].entry.etag.clone() else {
            return Err(Error::BackendFailed("a file has no revision".to_owned()));
        };
        if a.fault == Some(Fault::ReplaceWritesFirst) {
            self.put_bytes(id, bytes);
        }
        if &current != expect && a.fault != Some(Fault::ReplaceIgnoresRevision) {
            return Err(Error::RevisionConflict {
                current: if a.fault == Some(Fault::ReplaceWrongCurrent) {
                    expect.clone()
                } else {
                    current
                },
            });
        }
        self.put_bytes(id, bytes);
        self.log_change(id.as_str(), ChangeKind::Updated);
        Ok(self.nodes[id.as_str()].entry.clone())
    }

    fn put_bytes(&mut self, id: &EntryId, bytes: &[u8]) {
        let media = self.nodes[id.as_str()]
            .entry
            .media_type
            .clone()
            .map_or_else(|| "application/octet-stream".to_owned(), |m| m.0);
        let file_ref = make_ref(bytes, &media);
        self.blobs.insert(file_ref.iri.canonical(), bytes.to_vec());
        let t = self.now();
        let e = &mut self.nodes.get_mut(id.as_str()).expect("checked").entry;
        e.etag = Some(revision_of(&file_ref.sha256));
        e.size = Some(bytes.len() as u64);
        e.file_ref = Some(file_ref);
        e.modified = Some(t);
    }
}
