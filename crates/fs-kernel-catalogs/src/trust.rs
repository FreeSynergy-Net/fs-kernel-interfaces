//! Pattern: Strategy – "may this catalog file from this source be believed?"; each way of vouching (a detached
//! `OpenPGP` signature of the catalog, a TUF root) is one object in the one registry type. Deviation: a source may
//! demand several objects at once; the module asks each and all must vouch (that fold lives in the module, not here).
//!
//! Who reads what: the catalog KIND reads serial and expiry out of its own file format ([`Claims`]) and hands them
//! in; a trust object never parses a catalog format, so the same object serves the next kind of catalog. The claims
//! count only if the proof holds for the very bytes they were read from.
//!
//! What proves a file is ASKED for by name through [`Proofs`] (a signature is one file, a TUF chain is many): the
//! object knows the names, the delivery knows the places, and the object itself never touches a network or a path.

use fs_kernel_signing::Digest;

use crate::proofs::NoProofs;
use crate::registry::Keyed;
use crate::{FileName, Memory, Proofs, Source};

/// What a catalog file says about itself, read by its kind's format BEFORE it is believed. The reader of these two
/// values ([`Exchange::claims`](crate::Exchange::claims)) is the only code that touches unvouched bytes; it is small and bounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claims {
    /// The serial written into the file; counts up with every publish.
    pub serial: u64,
    /// Until when the file says it is valid, in seconds since the Unix epoch (UTC); `None` when the format has no expiry; such a file is refused (`NoExpiry`), so a format that cannot state an expiry cannot be a catalog source.
    pub expires: Option<u64>,
}

/// The last file accepted from a source: what the module stores and hands in at the next fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// Its serial.
    pub serial: u64,
    /// SHA-256 of its bytes. Makes "same serial, other bytes" visible.
    pub digest: Digest,
}

/// One catalog file as it came from a source, before anything in it is believed.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Fetched<'a> {
    /// Where it came from.
    pub source: &'a Source,
    /// The name of the catalog file in its source (`catalog.xml`). A signature object asks for the proof beside this
    /// name (`catalog.xml.asc`); a TUF object looks this name up in the signed list of targets.
    pub name: &'a FileName,
    /// The catalog file.
    pub file: &'a [u8],
    /// What the file says about itself (read by the kind, not yet believed).
    pub claims: Claims,
    /// Now, in seconds since the Unix epoch (UTC); handed in so that a check can be repeated and tested.
    pub now: u64,
    /// What the source delivered beside the file, asked for by name (a `.asc`, the files of a TUF chain). Every
    /// answer is unvouched bytes; the object states a size limit with each question.
    pub proofs: &'a dyn Proofs,
    /// What the module remembers of this source: first contact, the last accepted file, or a store that cannot be
    /// read (which refuses every file, never counts as first contact).
    pub memory: Memory<'a>,
}

impl<'a> Fetched<'a> {
    /// A file from a source under its name there, with its own claims, at a moment, with the memory of the source
    /// (named by the caller, never defaulted); nothing delivered with it ([`NoProofs`]).
    #[must_use]
    pub fn new(
        source: &'a Source,
        name: &'a FileName,
        file: &'a [u8],
        claims: Claims,
        now: u64,
        memory: Memory<'a>,
    ) -> Self {
        Self {
            source,
            name,
            file,
            claims,
            now,
            proofs: &NoProofs,
            memory,
        }
    }

    /// With what the source delivered beside the file.
    #[must_use]
    pub fn with_proofs(mut self, proofs: &'a dyn Proofs) -> Self {
        self.proofs = proofs;
        self
    }
}

/// The proof that a catalog file was believed. Only a [`SourceTrust`] object makes one; the reader of the file asks for it.
/// The module that reads a source refuses a proof whose [`Vouched::by_key`] is not the key of a trust object that the
/// source demands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouched {
    by: String,
    seen: Seen,
}

impl Vouched {
    /// For trust objects only, after every check of the object held; `digest` is the SHA-256 the object measured
    /// over the file. A reviewer says NO to any other caller.
    #[must_use]
    pub fn by(trust: &dyn SourceTrust, serial: u64, digest: Digest) -> Self {
        Self {
            by: trust.key().to_owned(),
            seen: Seen { serial, digest },
        }
    }

    /// The key of the object that vouched (`openpgp-catalog`, `tuf`). Shown to the person: a source that only an
    /// `OpenPGP` signature vouches for is marked as such, never shown like a fully protected one.
    #[must_use]
    pub fn by_key(&self) -> &str {
        &self.by
    }

    /// Serial and hash of the accepted file; the module stores it and hands it in as [`Fetched::memory`] next time.
    #[must_use]
    pub fn seen(&self) -> &Seen {
        &self.seen
    }
}

/// Why a catalog file is not believed. Every case means: keep the last accepted catalog, say which case it was.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrustRefusal {
    /// The source has no file of the name the object needs ([`Proofs::proof`] answered `None`).
    Unsigned,
    /// The proof does not fit the file.
    Invalid,
    /// The proof fits, but its key is not trusted for this source; the fingerprint for the message.
    UnknownKey(String),
    /// The file is older than the one already accepted.
    Rollback {
        /// The serial already accepted.
        seen: u64,
        /// The serial of this file.
        got: u64,
    },
    /// The file has the serial of the one already accepted but other bytes: two different files under one serial.
    Forked {
        /// The serial both carry.
        serial: u64,
    },
    /// The file says itself that it is no longer valid ([`Claims::expires`] is not after [`Fetched::now`]).
    Expired,
    /// The file states no expiry ([`Claims::expires`] is `None`): it would be fresh for ever, so it is refused.
    NoExpiry,
    /// The object has no root of trust for this source (no key, no TUF root). It refuses; it never answers "fine".
    NoRoot,
    /// The check itself failed; first error line.
    Failed(String),
}

/// Pattern: Strategy - Vouches for catalog files in ONE way. [`Keyed::key`] names the way; the registry is `Registry<dyn SourceTrust>`.
pub trait SourceTrust: Keyed + Send + Sync {
    /// Checks the file, in this order: the proof over the bytes; then the claims – serial against
    /// [`Fetched::memory`] (lower: [`TrustRefusal::Rollback`]; equal with another hash: [`TrustRefusal::Forked`];
    /// equal with the same hash is the same file and is vouched for again), expiry against [`Fetched::now`]; a memory that cannot be read ([`Memory::Unreadable`]) and a file without
    /// expiry are refused.
    /// An object whose own proof carries a version and an expiry (TUF) uses the stricter of its own and the claims.
    /// The claims check is ONE function for every object: [`freshness`](crate::freshness).
    ///
    /// The object asks [`Fetched::proofs`] for what it needs, each question with a limit it fixes itself, and a
    /// bounded number of questions (a chain has a longest length the object names). A [`ProofFault`](crate::ProofFault)
    /// is [`TrustRefusal::Failed`], never "no proof". An object whose proof is a chain that moves on (a TUF root
    /// that was rotated) keeps the newest link it has believed between calls ITSELF, in a place handed to it when it
    /// is built: after a rotation an older root no longer opens anything, even when the source withholds the new one.
    /// What is kept is kept PER SOURCE, it only moves forward, and a kept state that cannot be read is
    /// [`TrustRefusal::Failed`], never "first contact": a deleted or broken store must not reopen the old root.
    ///
    /// # Errors
    /// [`TrustRefusal`]: which check failed. Without a root for the source the answer is [`TrustRefusal::NoRoot`].
    fn check(&self, fetched: &Fetched<'_>) -> Result<Vouched, TrustRefusal>;
}
