//! Pattern: Strategy – the reader side of [`Signer`](crate::Signer): one verifier object per signature kind, held in
//! the one registry type under the kind's name. Deviation: the object holds its trusted public keys itself (as a
//! signer holds its private ones), so no caller can pass a key in "just for this check".

use std::path::Path;

use fs_kernel_registry::Keyed;

use crate::{Digest, SignatureKind};

/// What is to be checked: the file, the hash the catalog names for it, and the detached signature if the kind has one.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct VerifyRequest<'a> {
    /// The file as fetched.
    pub artifact: &'a Path,
    /// SHA-256 the description names. The verifier measures the file and refuses another hash BEFORE it looks at a signature.
    pub digest: &'a Digest,
    /// The detached signature as fetched; `None` when none was delivered or the kind embeds its signature.
    pub signature: Option<&'a [u8]>,
    /// The time the check counts for, in Unix seconds: the clock of whoever asks, the same one the catalog was judged
    /// at. A verifier whose proof depends on time (expiry, "signed in the future") judges at THIS time. `None`: the
    /// caller has none, and the verifier uses the system clock.
    pub now: Option<u64>,
}

impl<'a> VerifyRequest<'a> {
    /// A request for a file and the hash its description names; no detached signature yet.
    #[must_use]
    pub fn new(artifact: &'a Path, digest: &'a Digest) -> Self {
        Self {
            artifact,
            digest,
            signature: None,
            now: None,
        }
    }

    /// Judged at `now` (Unix seconds), the caller's clock.
    #[must_use]
    pub fn at(mut self, now: u64) -> Self {
        self.now = Some(now);
        self
    }

    /// With the detached signature as fetched.
    #[must_use]
    pub fn with_signature(mut self, signature: &'a [u8]) -> Self {
        self.signature = Some(signature);
        self
    }
}

/// The proof that a file was checked. Only a [`Verifier`] makes one (through [`Verifier::verify`]); whoever installs
/// asks for this value, so "install unchecked" does not type-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    digest: Digest,
    kind: String,
    fingerprint: String,
}

impl Verified {
    /// For verifier objects only: call it after hash AND signature held. A reviewer says NO to any other caller.
    ///
    /// Fails closed: `None` for the kind [`SignatureKind::NONE`]. "No signature" is not a kind of signature, so no
    /// object can vouch under that name and an unsigned artifact never becomes `Verified`.
    #[must_use]
    pub fn by(verifier: &dyn Verifier, digest: Digest, fingerprint: String) -> Option<Self> {
        let kind = verifier.key();
        (kind != SignatureKind::NONE).then(|| Self {
            digest,
            kind: kind.to_owned(),
            fingerprint,
        })
    }

    /// The hash that was measured and signed.
    #[must_use]
    pub fn digest(&self) -> &Digest {
        &self.digest
    }

    /// The signature kind that vouched (the key of the verifier object).
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The fingerprint of the key that signed.
    #[must_use]
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
}

/// Why a file is not trusted. Every case means: do not install, say which case it was.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VerifyError {
    /// The file does not have the hash of the description.
    DigestMismatch,
    /// No signature was delivered.
    Missing,
    /// The signature does not fit the file.
    Invalid,
    /// The signature fits, but its key is not one this object trusts (or it is revoked); the fingerprint for the message.
    UnknownKey(String),
    /// The file could not be read or the check itself failed; first error line.
    Failed(String),
}

/// Pattern: Strategy - Checks files of ONE signature kind. [`Keyed::key`] is the kind's name (`openpgp-detached`); the registry of
/// verifiers is `Registry<dyn Verifier>`, and a kind without an object in it is refused by the caller, never skipped.
///
/// The unsigned case is decided here, for every reader: there is NO verifier under [`SignatureKind::NONE`], and an
/// artifact without a signature (`Artifact.signature = None`, or the kind `none`) is not installed. A matching hash
/// alone proves nothing about who built the file; trusting it would need a proof type of its own and the word of the user.
pub trait Verifier: Keyed + Send + Sync {
    /// Checks hash, then signature.
    ///
    /// # Errors
    /// [`VerifyError`]: which of the checks failed.
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError>;
}
