//! The fake signer: knows some key names, writes `<artifact>.sig` next to the artifact.
//!
//! Pattern: Strategy (one signer object of the kind `fake-detached`).

use std::path::PathBuf;

use fs_kernel_registry::Keyed;

use super::KIND;
use super::wire::{self, Wire};
use crate::{Digest, KeyRef, PublicKey, Purpose, SignError, SignRequest, Signature, Signer};

/// A signer over a few named keys; `down` makes the key store refuse everything.
#[derive(Debug, Clone)]
pub struct FakeSigner {
    keys: Vec<String>,
    down: bool,
    only: Option<Purpose>,
}

impl FakeSigner {
    /// A signer that has these keys.
    #[must_use]
    pub fn new(keys: &[&str]) -> Self {
        Self {
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            down: false,
            only: None,
        }
    }

    /// The same signer, as one of an EMBEDDED kind would be: it carries `purpose` and nothing else.
    #[must_use]
    pub fn only(mut self, purpose: Purpose) -> Self {
        self.only = Some(purpose);
        self
    }

    /// The same signer with a key store that cannot be reached.
    #[must_use]
    pub fn down(mut self) -> Self {
        self.down = true;
        self
    }

    /// Signs like [`Signer::sign`], and the signature stops counting after `until` (Unix seconds).
    ///
    /// # Errors
    /// The same as [`Signer::sign`].
    pub fn sign_until(
        &self,
        request: &SignRequest<'_>,
        until: u64,
    ) -> Result<Signature, SignError> {
        self.make(request, Some(until), std::slice::from_ref(request.purpose))
    }

    /// Signs like [`Signer::sign`], but the signed part names exactly `purposes` (none, or several): what a real
    /// signer does when it is told so (`gpg` with no or two `--sig-notation`). For the rules that need such a signature.
    ///
    /// # Errors
    /// The same as [`Signer::sign`].
    pub fn sign_naming(
        &self,
        request: &SignRequest<'_>,
        purposes: &[Purpose],
    ) -> Result<Signature, SignError> {
        self.make(request, None, purposes)
    }

    fn make(
        &self,
        request: &SignRequest<'_>,
        until: Option<u64>,
        purposes: &[Purpose],
    ) -> Result<Signature, SignError> {
        if self.down {
            return Err(SignError::Refused("the key store cannot be reached".into()));
        }
        if self
            .only
            .as_ref()
            .is_some_and(|only| only != request.purpose)
        {
            return Err(SignError::Refused(format!(
                "this kind cannot carry the purpose {}",
                request.purpose
            )));
        }
        let key = request.key.as_str();
        if !self.keys.iter().any(|k| k == key) {
            return Err(SignError::UnknownKey(key.to_owned()));
        }
        let bytes =
            std::fs::read(request.artifact).map_err(|e| SignError::Failed(e.kind().to_string()))?;
        if &Digest::of(&bytes) != request.digest {
            return Err(SignError::DigestMismatch);
        }
        let text = wire::write(&Wire {
            fingerprint: wire::subkey_of(key),
            until,
            hashed: purposes.to_vec(),
            unhashed: Vec::new(),
            mac: wire::mac(key, request.digest, until, purposes),
        });
        let mut file = request.artifact.as_os_str().to_owned();
        file.push(".sig");
        let file = PathBuf::from(file);
        std::fs::write(&file, text).map_err(|e| SignError::Failed(e.kind().to_string()))?;
        Ok(Signature::Detached { file })
    }
}

impl Keyed for FakeSigner {
    fn key(&self) -> &str {
        KIND
    }
}

impl Signer for FakeSigner {
    fn sign(&self, request: &SignRequest<'_>) -> Result<Signature, SignError> {
        self.make(request, None, std::slice::from_ref(request.purpose))
    }

    fn public_key(&self, key: &KeyRef) -> Result<PublicKey, SignError> {
        if self.down {
            return Err(SignError::Refused("the key store cannot be reached".into()));
        }
        if !self.keys.iter().any(|k| k == key.as_str()) {
            return Err(SignError::UnknownKey(key.as_str().to_owned()));
        }
        Ok(PublicKey {
            fingerprint: wire::primary_of(key.as_str()),
            bytes: format!("public part of {}", key.as_str()).into_bytes(),
        })
    }
}
