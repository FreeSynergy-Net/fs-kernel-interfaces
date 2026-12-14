//! The broken objects: a signer, a verifier and a stage around the fake, each breaking what its `Fault` says.
//!
//! Pattern: Decorator.

use std::sync::Arc;

use fs_kernel_registry::Keyed;
use fs_kernel_signing::fake::{FakeSigner, FakeVerifier};
use fs_kernel_signing::{
    Digest, KeyRef, PublicKey, SignError, SignRequest, Signature, Signer, Stage, Staged, Verified,
    Verifier, VerifyError, VerifyRequest,
};

use super::Fault;

pub(crate) struct MSigner {
    pub(crate) inner: FakeSigner,
    pub(crate) fault: Fault,
}

impl Keyed for MSigner {
    fn key(&self) -> &str {
        self.inner.key()
    }
}

impl Signer for MSigner {
    fn sign(&self, request: &SignRequest<'_>) -> Result<Signature, SignError> {
        match self.fault {
            Fault::SignerSignsUnknownKey => {
                let known = KeyRef::new("release").expect("a key");
                let key = if self.inner.public_key(request.key).is_ok() {
                    request.key
                } else {
                    &known
                };
                self.inner.sign(&SignRequest {
                    key,
                    ..request.clone()
                })
            }
            Fault::SignerIgnoresDigest => {
                let measured = Digest::of(&std::fs::read(request.artifact).unwrap_or_default());
                self.inner.sign(&SignRequest {
                    digest: &measured,
                    ..request.clone()
                })
            }
            Fault::SignerChangesArtifact => {
                let made = self.inner.sign(request);
                if made.is_ok() {
                    let mut text = std::fs::read(request.artifact).unwrap_or_default();
                    text.push(b'\n');
                    let _ = std::fs::write(request.artifact, text);
                }
                made
            }
            _ => self.inner.sign(request),
        }
    }

    fn public_key(&self, key: &KeyRef) -> Result<PublicKey, SignError> {
        match (self.fault, self.inner.public_key(key)) {
            (Fault::PublicKeyOfUnknownKey, Err(SignError::UnknownKey(_))) => self
                .inner
                .public_key(&KeyRef::new("release").expect("a key")),
            (_, answer) => answer,
        }
    }
}

pub(crate) struct MVerifier {
    pub(crate) inner: FakeVerifier,
    pub(crate) fault: Fault,
}

impl Keyed for MVerifier {
    fn key(&self) -> &str {
        self.inner.key()
    }
}

impl MVerifier {
    fn yes(&self, digest: &Digest, fingerprint: &str) -> Result<Verified, VerifyError> {
        Verified::by(self, digest.clone(), fingerprint.to_owned()).ok_or(VerifyError::Invalid)
    }
}

impl Verifier for MVerifier {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        let answer = match self.fault {
            Fault::VerifyIgnoresDigest => {
                let measured = Digest::of(&std::fs::read(request.artifact).unwrap_or_default());
                let mut other = VerifyRequest::new(request.artifact, &measured);
                other.signature = request.signature;
                other.now = request.now;
                self.inner.verify(&other)
            }
            Fault::ExpiryIgnored => {
                let mut other = request.clone();
                other.now = Some(0);
                self.inner.verify(&other)
            }
            Fault::PanicOnEmptySignature => {
                assert!(request.signature != Some(&[][..]), "empty signature");
                self.inner.verify(request)
            }
            _ => self.inner.verify(request),
        };
        let fp = "fp-release";
        match (self.fault, answer) {
            (Fault::AnySignatureAccepted, Err(VerifyError::Invalid))
            | (Fault::MissingSignatureAccepted, Err(VerifyError::Missing)) => {
                self.yes(request.digest, fp)
            }
            (Fault::UnknownKeyAccepted, Err(VerifyError::UnknownKey(fp))) => {
                self.yes(request.digest, &fp)
            }
            (Fault::ReadErrorAccepted, Err(VerifyError::Failed(_))) => self.yes(request.digest, fp),
            (Fault::SignatureNotBoundToFile, Err(VerifyError::Invalid))
                if request
                    .signature
                    .is_some_and(|s| s.starts_with(b"fp-release\n")) =>
            {
                self.yes(request.digest, fp)
            }
            (Fault::ProofForOtherDigest, Ok(_)) => {
                self.yes(&Digest::of(b"zzconf mutant: another file"), fp)
            }
            (Fault::ProofWithOtherFingerprint, Ok(_)) => self.yes(request.digest, "fp-other"),
            (_, answer) => answer,
        }
    }
}

pub(crate) struct MStage {
    pub(crate) inner: Box<dyn Stage>,
    pub(crate) any: Option<Arc<Staged>>,
}

impl Stage for MStage {
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>> {
        self.inner.staged(digest).or_else(|| self.any.clone())
    }
}
