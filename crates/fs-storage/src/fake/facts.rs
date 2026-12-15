//! `stat_by_ref` in the fake: the facts of a file found by its checksum, only where the asker may see it.
//!
//! Pattern: Guard (a node passes `node_for` before its facts are given).

use super::access::{Actor, Mode};
use super::state::World;
use crate::error::{Error, Result};
use crate::facts::StorageFacts;
use crate::ids::EntryId;
use fs_types::FileRef;

/// The checksum of a file as hex text (the id of a not found answer).
fn hex_of(file: &FileRef) -> String {
    use std::fmt::Write;
    file.sha256.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

impl World {
    /// The facts of the first live file with this reference that the asker may see.
    pub(super) fn facts_of_ref(
        &self,
        a: &Actor,
        file: &FileRef,
        leak: bool,
    ) -> Result<StorageFacts> {
        self.nodes
            .iter()
            .filter(|(_, n)| n.trashed_from.is_none() && n.entry.file_ref.as_ref() == Some(file))
            .filter(|(k, _)| {
                leak || self
                    .node_for(a, &EntryId((*k).clone()), Mode::Structure)
                    .is_ok()
            })
            .find_map(|(_, n)| StorageFacts::of_entry(&n.entry))
            .ok_or_else(|| Error::NotFound(EntryId(hex_of(file))))
    }
}
