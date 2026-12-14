//! The fake is its own conformance fixture.
//!
//! Pattern: Adapter (the fake adapts itself to the fixture of the rules).

use std::path::PathBuf;
use std::sync::Arc;

use super::wire;
use super::{FakeSigner, FakeStage, FakeVerifier};
use crate::conformance::{ConformanceFixture, SinglePurpose};
use crate::{KeyRef, Purpose, SignError, SignRequest, Signature, Signer, Stage, Staged, Verifier};

/// A signer, a verifier and a stage that agree on three keys: `release` (trusted), `other` (the signer has it, the
/// verifier does not trust it) and `revoked` (the verifier lists it as revoked). Files go below `dir`.
#[derive(Debug, Clone)]
pub struct FakeSigning {
    dir: PathBuf,
}

impl FakeSigning {
    /// A fake that writes its files below `dir`.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn signer_object() -> FakeSigner {
        FakeSigner::new(&["release", "other", "revoked"])
    }
}

impl ConformanceFixture for FakeSigning {
    fn signer(&self) -> Box<dyn Signer> {
        Box::new(Self::signer_object())
    }

    fn verifier(&self) -> Box<dyn Verifier> {
        Box::new(FakeVerifier::new(&["release", "revoked"], &["revoked"]))
    }

    fn stage(&self) -> Box<dyn Stage> {
        Box::new(FakeStage::new())
    }

    fn workdir(&self) -> PathBuf {
        self.dir.clone()
    }

    fn key(&self) -> KeyRef {
        KeyRef::new("release").expect("a key name")
    }

    fn other_key(&self) -> Option<KeyRef> {
        KeyRef::new("other")
    }

    fn revoked_key(&self) -> Option<KeyRef> {
        KeyRef::new("revoked")
    }

    fn unreachable_signer(&self) -> Option<Box<dyn Signer>> {
        Some(Box::new(Self::signer_object().down()))
    }

    fn sign_until(
        &self,
        request: &SignRequest<'_>,
        until: u64,
    ) -> Option<Result<Signature, SignError>> {
        Some(Self::signer_object().sign_until(request, until))
    }

    fn stage_holding(&self, held: &[Arc<Staged>]) -> Option<Box<dyn Stage>> {
        let stage = held.iter().fold(FakeStage::new(), |stage, one| {
            stage.holding(Arc::clone(one))
        });
        Some(Box::new(stage))
    }

    fn sign_naming(
        &self,
        request: &SignRequest<'_>,
        purposes: &[Purpose],
    ) -> Option<Result<Signature, SignError>> {
        Some(Self::signer_object().sign_naming(request, purposes))
    }

    fn with_purpose_changed(&self, signature: &[u8], to: &Purpose) -> Option<Vec<u8>> {
        wire::with_hashed(signature, vec![to.clone()])
    }

    fn with_unhashed_purpose(&self, signature: &[u8], purpose: &Purpose) -> Option<Vec<u8>> {
        wire::with_unhashed(signature, vec![purpose.clone()])
    }

    fn single_purpose(&self) -> Option<SinglePurpose> {
        let purpose = Purpose::embedded();
        Some(SinglePurpose {
            signer: Box::new(Self::signer_object().only(purpose.clone())),
            verifier: Box::new(
                FakeVerifier::new(&["release", "revoked"], &["revoked"]).only(purpose.clone()),
            ),
            purpose,
        })
    }
}
