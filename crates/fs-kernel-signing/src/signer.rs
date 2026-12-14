//! Pattern: Strategy – the one interface "sign this artifact"; each signature kind is one object.

use std::path::{Path, PathBuf};

use fs_kernel_registry::Keyed;

use crate::{Digest, Fingerprint, KeyRef, Purpose};

/// What is to be signed: the file, the hash the caller measured, the name of the key, and what the signature is FOR.
#[derive(Debug, Clone)]
pub struct SignRequest<'a> {
    /// The file. A signer that only needs the hash (detached kinds over a remote key store) does not read it.
    pub artifact: &'a Path,
    /// SHA-256 of `artifact` as the caller measured it. The signer refuses when the file does not have this hash.
    pub digest: &'a Digest,
    /// Which key. The signer resolves the name; an unknown name is [`SignError::UnknownKey`].
    pub key: &'a KeyRef,
    /// What the signature is for (`package`, `catalog`, ...), set by the caller that knows what it signs, never derived
    /// from the file. There is no default. A detached kind writes it into the signed part of the signature; a signer
    /// of an EMBEDDED kind refuses any purpose but [`Purpose::embedded`] with [`SignError::Refused`].
    pub purpose: &'a Purpose,
}

/// What signing produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signature {
    /// A separate signature file next to the artifact; the artifact is unchanged.
    Detached {
        /// The signature file.
        file: PathBuf,
    },
    /// The signature is inside the artifact now, so the artifact has a NEW hash. Everything after signing (catalog
    /// entry, approval, mirrors) uses this hash, never the one from before.
    Embedded {
        /// SHA-256 of the signed artifact.
        digest: Digest,
    },
}

/// The public half a reader needs to check a signature (a key file, a certificate chain), as the bytes to publish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    /// The fingerprint of the PRIMARY key (certificate), the one a [`Verified`](crate::Verified) names.
    pub fingerprint: Fingerprint,
    /// The public material in the kind's own open format (e.g. an armored OpenPGP key).
    pub bytes: Vec<u8>,
}

/// Why nothing was signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    /// The signer has no key of this name.
    UnknownKey(String),
    /// The file does not have the hash of the request.
    DigestMismatch,
    /// The key store said no, the kind cannot carry the purpose of the request (an embedded kind signs for
    /// [`Purpose::embedded`] only), or the store cannot be reached; the text is for the log and never contains key material.
    Refused(String),
    /// The signing tool failed; first error line.
    Failed(String),
}

/// Pattern: Strategy - Signs artifacts of ONE signature kind. [`Keyed::key`] is the kind's name (`openpgp-detached`); the registry of
/// signers is `Registry<dyn Signer>`, the same shape as the registry of [`Verifier`](crate::Verifier)s. The key stays behind this object: no method returns it, and an
/// implementation must not write it to a file, the environment of a child process it does not own, or a log.
pub trait Signer: Keyed + Send + Sync {
    /// Signs the artifact.
    ///
    /// # Errors
    /// [`SignError`]: unknown key, wrong hash, refused by the key store, or the tool failed.
    fn sign(&self, request: &SignRequest<'_>) -> Result<Signature, SignError>;

    /// The public half of a key, for the catalog and the readers.
    ///
    /// # Errors
    /// [`SignError::UnknownKey`] for an unknown name.
    fn public_key(&self, key: &KeyRef) -> Result<PublicKey, SignError>;
}
