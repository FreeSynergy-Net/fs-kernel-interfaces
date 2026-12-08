//! Pattern: Repository (typed view) – what the software kind can do beyond the six verbs of [`Catalog`].

use std::path::{Path, PathBuf};

use fs_kernel_signing::{KeyRef, Signer};

use super::{Artifact, Cell, Declaration};
use crate::{Catalog, CatalogError, Exchange};

/// A catalog file that was written and signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    /// The catalog file.
    pub file: PathBuf,
    /// Its detached signature.
    pub signature: PathBuf,
    /// The serial written into it; counts up with every publish, so a reader sees a rollback.
    pub serial: u64,
}

/// Pattern: Repository (typed view) - The software catalog. The build workflow talks to the catalog only through this trait: it reads what is declared
/// and what exists, and records what it built. Signing the catalog file is part of this kind (`AppStream` has no
/// signature of its own), not of a target.
pub trait SoftwareCatalog: Catalog {
    /// The key of the [`VersionOrder`](super::VersionOrder) this catalog follows (`appstream`). Whoever asks "which
    /// release is newer" takes the object under this key; a catalog never leaves the order to its reader.
    fn version_order(&self) -> &str;

    /// What every package wants.
    fn declarations(&self) -> Vec<Declaration>;

    /// The artifact of a cell; `None` when the cell is not built yet.
    fn artifact(&self, cell: &Cell) -> Option<Artifact>;

    /// Records an artifact: adds it, or merges its mirrors into the one already there (same cell, same hash).
    /// Recording the same artifact twice changes nothing.
    ///
    /// # Errors
    /// [`CatalogError::Format`] when the cell is not declared, or an artifact with ANOTHER hash exists for the cell
    /// (a released file is never replaced; a new file is a new version).
    fn record(&mut self, artifact: Artifact) -> Result<(), CatalogError>;

    /// Writes the catalog in `format` into `dir` and signs the file with `key`. Only mirrors that are
    /// [`offered`](super::MirrorState::offered) are written for readers.
    ///
    /// # Errors
    /// [`CatalogError::NotWritable`] for a read-only format, [`CatalogError::Failed`] when signing fails.
    fn publish(
        &self,
        format: &dyn Exchange,
        signer: &dyn Signer,
        key: &KeyRef,
        dir: &Path,
    ) -> Result<Published, CatalogError>;
}
