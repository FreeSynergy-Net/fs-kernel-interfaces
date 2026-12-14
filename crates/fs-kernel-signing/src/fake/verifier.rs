//! The fake verifier: trusts some keys, lists some as revoked, judges at the caller's time.
//!
//! Pattern: Strategy (one verifier object of the kind `fake-detached`); fails closed: every error path is an `Err`.

use fs_kernel_registry::Keyed;

use super::KIND;
use super::wire;
use crate::{Digest, Verified, Verifier, VerifyError, VerifyRequest};

/// A verifier over named keys; a revoked key is as unknown as one never trusted.
#[derive(Debug, Clone)]
pub struct FakeVerifier {
    trusted: Vec<String>,
    revoked: Vec<String>,
}

impl FakeVerifier {
    /// A verifier that trusts `trusted` and has revoked `revoked`.
    #[must_use]
    pub fn new(trusted: &[&str], revoked: &[&str]) -> Self {
        let own = |names: &[&str]| names.iter().map(|k| (*k).to_owned()).collect();
        Self {
            trusted: own(trusted),
            revoked: own(revoked),
        }
    }

    fn key_of(&self, fingerprint: &str) -> Option<&str> {
        let name = fingerprint.strip_prefix("fp-")?;
        let live = !self.revoked.iter().any(|k| k == name);
        self.trusted
            .iter()
            .find(|k| live && *k == name)
            .map(String::as_str)
    }
}

impl Keyed for FakeVerifier {
    fn key(&self) -> &str {
        KIND
    }
}

impl Verifier for FakeVerifier {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        let bytes = std::fs::read(request.artifact)
            .map_err(|e| VerifyError::Failed(e.kind().to_string()))?;
        if &Digest::of(&bytes) != request.digest {
            return Err(VerifyError::DigestMismatch);
        }
        let signature = request.signature.ok_or(VerifyError::Missing)?;
        let wire = wire::read(signature).ok_or(VerifyError::Invalid)?;
        let key = self
            .key_of(&wire.fingerprint)
            .ok_or_else(|| VerifyError::UnknownKey(wire.fingerprint.clone()))?;
        if wire.mac != wire::mac(key, request.digest, wire.until) {
            return Err(VerifyError::Invalid);
        }
        let now = match request.now {
            Some(now) => now,
            None => std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| VerifyError::Failed(e.to_string()))?
                .as_secs(),
        };
        if wire.until.is_some_and(|until| now > until) {
            return Err(VerifyError::Invalid);
        }
        Verified::by(self, request.digest.clone(), wire.fingerprint).ok_or(VerifyError::Invalid)
    }
}
