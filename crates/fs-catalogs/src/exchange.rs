//! Pattern: Adapter – one object per file format of a kind (software: `AppStream` collection XML).

use crate::registry::Named;
use crate::{CatalogError, Entry};

/// Reads and writes ONE file format of ONE kind of catalog. Rule of the house: read everything, write only open
/// formats; a format we only read says so in [`Exchange::writes`]. A new format is a new object in the kind's list.
pub trait Exchange: Named + Send + Sync {
    /// The catalog kind this format belongs to (`software`).
    fn kind(&self) -> &str;

    /// True when [`Exchange::write`] is offered (an open format).
    fn writes(&self) -> bool;

    /// Reads entries from the bytes of one file.
    ///
    /// # Errors
    /// [`CatalogError::Format`] when the bytes are not this format.
    fn read(&self, bytes: &[u8]) -> Result<Vec<Box<dyn Entry>>, CatalogError>;

    /// Writes entries as one file. Same entries in, same bytes out (a signature and a diff depend on it).
    ///
    /// # Errors
    /// [`CatalogError::NotWritable`] for a read-only format, [`CatalogError::Format`] for an entry of another kind.
    fn write(&self, entries: &[&dyn Entry]) -> Result<Vec<u8>, CatalogError>;
}
