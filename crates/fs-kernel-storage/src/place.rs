//! Where an entry lives: its parent and whether it is live or in the trash.
//!
//! Pattern: Value object (two small answers a provider gives about one entry; never a bare `String` or `bool`).

use crate::ids::EntryId;

/// What an entry hangs below (the answer of `StorageProvider::parent_of`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Parent {
    /// Below this folder.
    Of(EntryId),
    /// The entry is the top of a root; the id is the root's id (`Root::id`).
    Root(EntryId),
}

/// Where an entry stands (the answer of `StorageProvider::place_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Place {
    /// A normal entry.
    Live,
    /// In the trash, or below a trashed folder.
    Trash,
}
