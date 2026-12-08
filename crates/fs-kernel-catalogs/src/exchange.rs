//! Pattern: Adapter – one object per file format of a kind (software: `AppStream` collection XML).

use crate::registry::Keyed;
use crate::{CatalogError, Claims, Entry, Vouched};

/// Something in the file that was left out, with the reason. Nothing is dropped silently: a list on screen and a
/// log can say what is missing and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// What it was, as far as it could be named (an entry id, an artifact address); `None` when it had no name.
    pub what: Option<String>,
    /// Why it was left out, one line.
    pub reason: String,
}

/// What reading one file gave.
#[derive(Default)]
#[non_exhaustive]
pub struct Reading {
    /// The entries that were read.
    pub entries: Vec<Box<dyn Entry>>,
    /// What was left out (an entry of an unknown shape, an artifact without a hash ...). Empty when all was read.
    pub skipped: Vec<Skipped>,
}

impl Reading {
    /// An empty reading, to be filled by the format object.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Pattern: Adapter - Reads and writes ONE file format of ONE kind of catalog. Rule of the house: read everything, write only open
/// formats; a format we only read says so in [`Exchange::writes`]. A new format is a new object in the kind's list.
///
/// Order of a fetch, fixed here: [`Exchange::claims`] on the raw bytes, then a
/// [`SourceTrust`](crate::SourceTrust) object vouches, and only with its [`Vouched`] the file is read in full.
pub trait Exchange: Keyed + Send + Sync {
    /// The catalog kind this format belongs to (`software`).
    fn kind(&self) -> &str;

    /// True when [`Exchange::write`] is offered (an open format).
    fn writes(&self) -> bool;

    /// What the file says about itself (serial, expiry). This is the ONLY code that runs on bytes nobody has vouched
    /// for yet, so it must stay small and bounded: it reads the head of the file, nothing else, builds no entries,
    /// follows no reference, and refuses a head larger than the format's own fixed limit.
    ///
    /// # Errors
    /// [`CatalogError::Format`] when the head is not this format or carries no serial.
    fn claims(&self, bytes: &[u8]) -> Result<Claims, CatalogError>;

    /// Reads the file in full. Asks for the proof that these bytes were believed: a file from a source brings the
    /// [`Vouched`] of that source's trust objects; a file the person picks by hand brings the one of the trust object
    /// that stands for "the person chose this file". There is no way to read without naming who vouched.
    ///
    /// The proof is tied to the bytes HERE: the reader measures the SHA-256 of `bytes` first and refuses when it is not
    /// `vouched.seen().digest`. A `Vouched` given for another file opens nothing.
    ///
    /// # Errors
    /// [`CatalogError::NotVouched`] when the bytes are not the vouched ones.
    /// [`CatalogError::Format`] when the bytes are not this format. A single entry that cannot be read is not an
    /// error: it goes into [`Reading::skipped`].
    fn read(&self, bytes: &[u8], vouched: &Vouched) -> Result<Reading, CatalogError>;

    /// Writes entries as one file. Same entries in, same bytes out (a signature and a diff depend on it).
    ///
    /// # Errors
    /// [`CatalogError::NotWritable`] for a read-only format, [`CatalogError::Format`] for an entry of another kind.
    fn write(&self, entries: &[&dyn Entry]) -> Result<Vec<u8>, CatalogError>;
}
