//! `stat_by_ref` in the fake: the facts of a file found by its checksum, only where the asker may see it.
//!
//! Pattern: Guard (a node passes `node_for` before its facts are given).

use super::access::{Actor, Mode};
use super::state::{Node, RefMode, World};
use crate::error::{Error, Result};
use crate::facts::StorageFacts;
use crate::ids::EntryId;
use fs_kernel_types::FileRef;

/// The checksum of a file as hex text (the id of a not found answer).
fn hex_of(file: &FileRef) -> String {
    use std::fmt::Write;
    file.sha256.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

impl World {
    /// The id of the file with this reference: the asker's OWN file first, otherwise the visible file with the smallest entry id (the map
    /// is ordered by id, so the choice does not depend on the order of insertion).
    pub(super) fn id_of_ref(&self, a: &Actor, file: &FileRef, mode: RefMode) -> Result<EntryId> {
        self.node_of_ref(a, file, mode)
            .map(|(id, _)| id)
            .ok_or_else(|| Error::NotFound(EntryId(hex_of(file))))
    }

    fn node_of_ref(&self, a: &Actor, file: &FileRef, mode: RefMode) -> Option<(EntryId, &Node)> {
        let seen: Vec<(EntryId, &Node)> = self
            .nodes
            .iter()
            .filter(|(_, n)| n.trashed_from.is_none() && n.entry.file_ref.as_ref() == Some(file))
            .filter(|(k, _)| {
                mode == RefMode::Leak
                    || self
                        .node_for(a, &EntryId((*k).clone()), Mode::Structure)
                        .is_ok()
            })
            .map(|(k, n)| (EntryId(k.clone()), n))
            .collect();
        let own = seen.iter().find(|(_, n)| n.entry.owner.id == a.who.id);
        if mode == RefMode::FirstVisible {
            seen.first().cloned()
        } else {
            own.or_else(|| seen.first()).cloned()
        }
    }

    /// The facts of the file with this reference (see [`World::id_of_ref`] for the choice).
    pub(super) fn facts_of_ref(
        &self,
        a: &Actor,
        file: &FileRef,
        mode: RefMode,
    ) -> Result<StorageFacts> {
        self.node_of_ref(a, file, mode)
            .and_then(|(_, n)| StorageFacts::of_entry(&n.entry))
            .ok_or_else(|| Error::NotFound(EntryId(hex_of(file))))
    }
}
