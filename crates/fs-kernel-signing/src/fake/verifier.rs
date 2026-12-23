//! The fake verifier: trusts some keys, lists some as revoked, judges at the caller's time and by the purpose.
//!
//! Pattern: Strategy (one verifier object of the kind `fake-detached`); fails closed: every error path is an `Err`.

use fs_kernel_registry::Keyed;

use super::KIND;
use super::wire::{self, Wire};
use crate::{Digest, Fingerprint, Purpose, Verified, Verifier, VerifyError, VerifyRequest};

/// A verifier over named keys; a revoked key is as unknown as one never trusted.
#[derive(Debug, Clone)]
pub struct FakeVerifier {
    trusted: Vec<String>,
    revoked: Vec<String>,
    only: Option<Purpose>,
}

impl FakeVerifier {
    /// A verifier that trusts `trusted` and has revoked `revoked`.
    #[must_use]
    pub fn new(trusted: &[&str], revoked: &[&str]) -> Self {
        let own = |names: &[&str]| names.iter().map(|k| (*k).to_owned()).collect();
        Self {
            trusted: own(trusted),
            revoked: own(revoked),
            only: None,
        }
    }

    /// The same verifier, as one of an EMBEDDED kind would be: it refuses a request that expects another purpose.
    #[must_use]
    pub fn only(mut self, purpose: Purpose) -> Self {
        self.only = Some(purpose);
        self
    }

    /// The trusted, not revoked key a signature names: by its signing subkey or by its primary.
    fn key_of(&self, fingerprint: &Fingerprint) -> Option<&str> {
        self.trusted
            .iter()
            .filter(|k| !self.revoked.contains(k))
            .find(|k| &wire::subkey_of(k) == fingerprint || &wire::primary_of(k) == fingerprint)
            .map(String::as_str)
    }

    /// The purpose, last of all checks: exactly ONE in the HASHED part, equal to the expected one. The unhashed
    /// part is never read.
    fn purpose_holds(wire: &Wire, expected: &Purpose) -> Result<(), VerifyError> {
        match wire.hashed.as_slice() {
            [one] if one == expected => Ok(()),
            [one] => Err(VerifyError::WrongPurpose {
                expected: expected.clone(),
                found: Some(one.clone()),
            }),
            [] => Err(VerifyError::WrongPurpose {
                expected: expected.clone(),
                found: None,
            }),
            [first, _, ..] => Err(VerifyError::SeveralPurposes {
                expected: expected.clone(),
                first: first.clone(),
            }),
        }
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
        if wire.mac != wire::mac(key, request.digest, wire.until, &wire.hashed) {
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
            return Err(VerifyError::Expired);
        }
        if let Some(only) = self.only.as_ref().filter(|only| *only != request.purpose) {
            return Err(VerifyError::WrongPurpose {
                expected: request.purpose.clone(),
                found: Some(only.clone()),
            });
        }
        Self::purpose_holds(&wire, request.purpose)?;
        Verified::by(
            self,
            request.purpose,
            request.digest.clone(),
            wire::primary_of(key),
        )
        .ok_or(VerifyError::Invalid)
    }
}
