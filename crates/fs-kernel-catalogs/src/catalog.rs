//! Pattern: Repository – a collection of descriptions with six verbs, the same for every kind of catalog.

use crate::{Delta, Exchange, Listing, Page, Query, Skipped, Source, Vouched};

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Imported {
    /// What changed in the catalog.
    pub delta: Delta,
    /// What the file held and was left out, with the reason.
    pub skipped: Vec<Skipped>,
}

/// Why a catalog operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    /// The bytes are not the format, or an entry is of another kind.
    Format(String),
    /// The format is read-only.
    NotWritable(String),
    /// A source with this id or address exists already.
    DuplicateSource(String),
    /// The two catalogs are of different kinds.
    KindMismatch,
    /// The bytes are not the bytes the proof was given for (their SHA-256 is not the one in the [`Vouched`]).
    NotVouched,
    /// Storage or network failed; first error line.
    Failed(String),
}

/// Pattern: Repository - A catalog: descriptions of things of ONE kind. Every kind (software, later movies, medicine, resources) offers
/// exactly these verbs; what a kind can do beyond them is its own trait on top (software:
/// [`SoftwareCatalog`](crate::software::SoftwareCatalog)).
pub trait Catalog: Send + Sync {
    /// The kind (`software`); equals the id of its [`CatalogKind`](crate::CatalogKind).
    fn kind(&self) -> &str;

    /// LIST: one page of all entries.
    ///
    /// # Errors
    /// [`CatalogError::Failed`].
    fn list(&self, page: &Page) -> Result<Listing, CatalogError>;

    /// SEARCH: one page of the entries a query finds.
    ///
    /// # Errors
    /// [`CatalogError::Failed`].
    fn search(&self, query: &Query) -> Result<Listing, CatalogError>;

    /// COMPARE: what `other` has that this catalog has not (added, removed, changed), by id and revision.
    ///
    /// # Errors
    /// [`CatalogError::KindMismatch`] for a catalog of another kind.
    fn compare(&self, other: &dyn Catalog) -> Result<Delta, CatalogError>;

    /// IMPORT: takes the entries of one file in; returns what that changed and what was left out. Importing the same
    /// file twice changes nothing. Like [`Exchange::read`] it asks for the proof that the bytes were believed, and it
    /// measures the bytes itself BEFORE it reads them: a proof given for another file is refused.
    ///
    /// # Errors
    /// [`CatalogError::NotVouched`] when the SHA-256 of `bytes` is not the one in `vouched`;
    /// [`CatalogError::Format`] when the bytes are not the format.
    fn import(
        &mut self,
        format: &dyn Exchange,
        bytes: &[u8],
        vouched: &Vouched,
    ) -> Result<Imported, CatalogError>;

    /// EXPORT: all entries as one file of the format.
    ///
    /// # Errors
    /// [`CatalogError::NotWritable`] for a read-only format.
    fn export(&self, format: &dyn Exchange) -> Result<Vec<u8>, CatalogError>;

    /// ADD SOURCE: one more place descriptions come from.
    ///
    /// # Errors
    /// [`CatalogError::DuplicateSource`].
    fn add_source(&mut self, source: Source) -> Result<(), CatalogError>;

    /// The sources, the built-in one first.
    fn sources(&self) -> Vec<Source>;
}
