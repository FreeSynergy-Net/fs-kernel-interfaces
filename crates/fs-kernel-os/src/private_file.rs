//! A small private file of the person below one of the person's places (the interim owner file is the first user).
//!
//! Pattern: Value Object (parse, don't validate) + Factory function. A [`PrivateFile`] is made only by [`private_file`] from an anchor and a
//! RELATIVE name (plain parts only). Every call walks from the anchor down by file handles (`openat` with `O_NOFOLLOW`, never a path looked
//! up again), so a link at ANY step is refused, and reads the facts of what it OPENED: a folder owned by this user and not writable by group
//! or others, a regular file with ONE link, owned by this user, with no group or other bits. The content is bounded by
//! [`MAX_PRIVATE_FILE`]. It needs no family object: it is a kernel call over an anchor.
//!
//! THE ANCHOR MUST COME FROM THE PROVED PLACES WALK (card K12): the components of the anchor's own path are followed (a link above it is not seen); only the
//! anchor itself and everything below it are checked. No caller builds an anchor by hand.
//!
//! HONEST LIMIT: the same user can always change his own files (the same-user limit of this layer); the call proves the file is plain and
//! private, not that its content is true. Where this system has no reader of the facts (not unix) every call refuses.

use std::path::{Component, Path, PathBuf};

use crate::Anchor;

/// The most bytes a private file may hold, read or written.
pub const MAX_PRIVATE_FILE: usize = 4096;

/// Pattern: Result Object - why a private file was not read, written or removed. The host maps `Missing` and the rest apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrivateFileRefusal {
    /// The file (or a folder on the way) is not there.
    Missing,
    /// A folder on the way is a link, not a folder, not owned by this user, or writable by group or others.
    NotAPlainFolder,
    /// The file is a link, a FIFO or no regular file.
    NotARegularFile,
    /// The file has another hard link.
    MoreLinks,
    /// The file is owned by somebody else.
    NotOwnedByUs,
    /// The file is open to group or others.
    OpenToOthers,
    /// The content is larger than [`MAX_PRIVATE_FILE`].
    TooLarge,
    /// The system said no for another reason.
    Unreadable,
    /// This system has no reader of the facts yet: nothing is read, written or removed.
    Unsupported,
}

/// What a write did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Written {
    /// The file was made or its content changed.
    Changed,
    /// The same content was there already: nothing was touched.
    Unchanged,
}

/// A private file of a place; made only by [`private_file`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateFile {
    anchor: PathBuf,
    parts: Vec<String>,
}

/// Parses the place `anchor`/`relative`: `relative` holds plain, non-empty parts only (no root, no `.`, no `..`, no empty part, no part
/// that is not text). The last part is the file, the others are the folders.
///
/// # Errors
/// [`PrivateFileRefusal::NotAPlainFolder`] when `relative` is empty or holds anything but plain parts.
pub fn private_file(anchor: &Anchor, relative: &Path) -> Result<PrivateFile, PrivateFileRefusal> {
    let mut parts = Vec::new();
    for part in relative.components() {
        match part {
            Component::Normal(text) => parts.push(
                text.to_str()
                    .filter(|t| !t.is_empty())
                    .ok_or(PrivateFileRefusal::NotAPlainFolder)?
                    .to_owned(),
            ),
            _ => return Err(PrivateFileRefusal::NotAPlainFolder),
        }
    }
    if parts.is_empty() {
        return Err(PrivateFileRefusal::NotAPlainFolder);
    }
    Ok(PrivateFile {
        anchor: anchor.path().to_path_buf(),
        parts,
    })
}

impl PrivateFile {
    /// The path as text for messages (never used to open anything).
    #[must_use]
    pub fn display_path(&self) -> PathBuf {
        let mut path = self.anchor.clone();
        path.extend(&self.parts);
        path
    }

    /// Reads the file: at most [`MAX_PRIVATE_FILE`] bytes.
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn read(&self) -> Result<Vec<u8>, PrivateFileRefusal> {
        imp::read(self)
    }

    /// Writes `bytes` (at most [`MAX_PRIVATE_FILE`]): the folders are made 0700 by the kernel, the file is written to a temporary file of the
    /// same folder (0600) and renamed over the name. The same content again changes nothing. An existing file that is not plain is refused,
    /// never replaced.
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn write(&self, bytes: &[u8]) -> Result<Written, PrivateFileRefusal> {
        if bytes.len() > MAX_PRIVATE_FILE {
            return Err(PrivateFileRefusal::TooLarge);
        }
        imp::write(self, bytes)
    }

    /// Removes the file; `Ok(false)` when it was not there. A link is removed as a link (never followed).
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn remove(&self) -> Result<bool, PrivateFileRefusal> {
        imp::remove(self)
    }
}

#[cfg(unix)]
mod imp;

#[cfg(not(unix))]
mod imp {
    use super::{PrivateFile, PrivateFileRefusal as R, Written};

    pub(super) fn read(_: &PrivateFile) -> Result<Vec<u8>, R> {
        Err(R::Unsupported)
    }
    pub(super) fn write(_: &PrivateFile, _: &[u8]) -> Result<Written, R> {
        Err(R::Unsupported)
    }
    pub(super) fn remove(_: &PrivateFile) -> Result<bool, R> {
        Err(R::Unsupported)
    }
}

#[cfg(all(test, unix))]
mod tests;
