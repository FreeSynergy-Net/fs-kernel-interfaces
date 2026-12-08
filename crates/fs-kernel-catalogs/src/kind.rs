//! Pattern: Abstract factory in a Registry – one object per kind of catalog; it opens catalogs of its kind and knows its formats.

use crate::registry::Keyed;
use crate::{Catalog, CatalogError, Exchange, Source};

/// Pattern: Abstract Factory in a Registry - One kind of catalog (`software`). The registry of kinds is the only place that knows which kinds exist; a new kind
/// is a new object there and touches no existing code.
pub trait CatalogKind: Keyed + Send + Sync {
    /// The standard the kind follows, by name (`AppStream 1.0 collection metadata`).
    fn standard(&self) -> &str;

    /// Opens a catalog of this kind over the given sources.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] when the storage cannot be opened.
    fn open(&self, sources: Vec<Source>) -> Result<Box<dyn Catalog>, CatalogError>;

    /// The file formats of this kind.
    fn exchanges(&self) -> Vec<Box<dyn Exchange>>;
}
