//! Pattern: Strategy – "may this catalog file from this source be believed?"; each way of vouching (a detached
//! `OpenPGP` signature of the catalog, a TUF root) is one object in the one registry type. Deviation: a source may
//! demand several objects at once; the module asks each and all must vouch (that fold lives in the module, not here).

use crate::Source;
use crate::registry::Keyed;

/// One catalog file as it came from a source, before anything is read from it.
#[derive(Debug, Clone)]
pub struct Fetched<'a> {
    /// Where it came from.
    pub source: &'a Source,
    /// The catalog file.
    pub file: &'a [u8],
    /// What came with it under the object's own name (a `.asc`, TUF metadata); `None` when nothing was delivered.
    pub proof: Option<&'a [u8]>,
    /// The highest serial already accepted from this source; `None` on first contact.
    pub seen_serial: Option<u64>,
}

/// The proof that a catalog file was believed. Only a [`SourceTrust`] object makes one; the reader of the file asks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouched {
    by: String,
    serial: u64,
}

impl Vouched {
    /// For trust objects only, after every check of the object held. A reviewer says NO to any other caller.
    #[must_use]
    pub fn by(trust: &dyn SourceTrust, serial: u64) -> Self {
        Self {
            by: trust.key().to_owned(),
            serial,
        }
    }

    /// The key of the object that vouched (`openpgp-catalog`, `tuf`). Shown to the person: a source that only an
    /// `OpenPGP` signature vouches for is marked as such, never shown like a fully protected one.
    #[must_use]
    pub fn by_key(&self) -> &str {
        &self.by
    }

    /// The serial of the accepted file; the module stores it as the new `seen_serial`.
    #[must_use]
    pub fn serial(&self) -> u64 {
        self.serial
    }
}

/// Why a catalog file is not believed. Every case means: keep the last accepted catalog, say which case it was.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrustRefusal {
    /// Nothing came with the file.
    Unsigned,
    /// The proof does not fit the file.
    Invalid,
    /// The proof fits, but its key is not trusted for this source; the fingerprint for the message.
    UnknownKey(String),
    /// The file is older than one already accepted (a rollback), or as old with other bytes.
    Rollback {
        /// The serial already accepted.
        seen: u64,
        /// The serial of this file.
        got: u64,
    },
    /// The file says itself that it is no longer valid.
    Expired,
    /// The object has no root of trust for this source (no key, no TUF root). It refuses; it never answers "fine".
    NoRoot,
    /// The check itself failed; first error line.
    Failed(String),
}

/// Vouches for catalog files in ONE way. [`Keyed::key`] names the way; the registry is `Registry<dyn SourceTrust>`.
pub trait SourceTrust: Keyed + Send + Sync {
    /// Checks the file: proof, serial against `seen_serial`, expiry.
    ///
    /// # Errors
    /// [`TrustRefusal`]: which check failed. Without a root for the source the answer is [`TrustRefusal::NoRoot`].
    fn check(&self, fetched: &Fetched<'_>) -> Result<Vouched, TrustRefusal>;
}
