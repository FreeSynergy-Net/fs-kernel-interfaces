//! Pattern: Strategy – the reader side of [`Signer`](crate::Signer): one verifier object per signature kind, held in
//! the one registry type under the kind's name. Deviation: the object holds its trusted public keys itself (as a
//! signer holds its private ones), so no caller can pass a key in "just for this check".

use std::path::Path;

use fs_kernel_registry::Keyed;

use crate::{Digest, Fingerprint, Purpose, SignatureKind};

/// What is to be checked: the file, the hash the catalog names for it, and the detached signature if the kind has one.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct VerifyRequest<'a> {
    /// The file as fetched.
    pub artifact: &'a Path,
    /// SHA-256 the description names. The verifier measures the file and refuses another hash BEFORE it looks at a signature.
    pub digest: &'a Digest,
    /// The purpose the caller EXPECTS (the installer expects `package`, the catalog reader `catalog`). Never "any": a
    /// signature made for another purpose, or for none, is refused.
    pub purpose: &'a Purpose,
    /// The detached signature as fetched; `None` when none was delivered or the kind embeds its signature.
    pub signature: Option<&'a [u8]>,
    /// The time the check counts for, in Unix seconds: the clock of whoever asks, the same one the catalog was judged
    /// at. A verifier whose proof depends on time (expiry, "signed in the future") judges at THIS time. `None`: the
    /// caller has none, and the verifier uses the system clock.
    pub now: Option<u64>,
}

impl<'a> VerifyRequest<'a> {
    /// A request for a file, the hash its description names and the purpose the caller expects; no detached signature yet.
    #[must_use]
    pub fn new(artifact: &'a Path, digest: &'a Digest, purpose: &'a Purpose) -> Self {
        Self {
            artifact,
            digest,
            purpose,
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
    purpose: Purpose,
    digest: Digest,
    kind: String,
    fingerprint: Fingerprint,
}

impl Verified {
    /// For verifier objects only: call it after hash, signature AND purpose held, with the purpose of the request (the one the
    /// caller EXPECTED and the signature was made for). A reviewer says NO to any other caller.
    ///
    /// Fails closed: `None` for the kind [`SignatureKind::NONE`]. "No signature" is not a kind of signature, so no
    /// object can vouch under that name and an unsigned artifact never becomes `Verified`.
    #[must_use]
    pub fn by(
        verifier: &dyn Verifier,
        purpose: &Purpose,
        digest: Digest,
        fingerprint: Fingerprint,
    ) -> Option<Self> {
        let kind = verifier.key();
        (kind != SignatureKind::NONE).then(|| Self {
            purpose: purpose.clone(),
            digest,
            kind: kind.to_owned(),
            fingerprint,
        })
    }

    /// The purpose that held: what the signature was made for and the caller expected (`package`, `catalog`...). A reader that acts
    /// on the proof compares it with ITS purpose: a proof for a package is no proof for a catalog.
    #[must_use]
    pub fn purpose(&self) -> &Purpose {
        &self.purpose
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

    /// The fingerprint of the PRIMARY key of the trusted certificate that signed (a subkey is mapped to its primary).
    #[must_use]
    pub fn fingerprint(&self) -> &Fingerprint {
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
    /// The signature fits, but its key is not one this object trusts (or it is revoked); the fingerprint the signature
    /// names, for the message.
    UnknownKey(Fingerprint),
    /// The signature was valid once, but its time is over (judged at `VerifyRequest::now`): the installer tells the
    /// person "expired", which is not "does not fit" and not "not trusted".
    Expired,
    /// The signature fits and is trusted, but it was made for another purpose, or for none (a signature from before
    /// purposes existed). `found` is the purpose the SIGNED part names, `None` for none.
    WrongPurpose {
        /// The purpose the request expected.
        expected: Purpose,
        /// The purpose the signed part names; `None` when it names none.
        found: Option<Purpose>,
    },
    /// The signed part names SEVERAL purposes, which would make one signature valid for all of them: refused. `first`
    /// is the first one, for the message.
    SeveralPurposes {
        /// The purpose the request expected.
        expected: Purpose,
        /// The first purpose the signed part names.
        first: Purpose,
    },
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
    /// Checks hash, then signature (key, time), then the purpose: exactly ONE purpose in the part the signature covers,
    /// equal to the expected one. A purpose outside the covered part (the unhashed area of an OpenPGP signature) is
    /// ignored. A verifier of an embedded kind refuses a request that expects another purpose than
    /// [`Purpose::embedded`].
    ///
    /// # Errors
    /// [`VerifyError`]: which of the checks failed.
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError>;
}
