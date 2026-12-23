//! Mutants of the fake: a signer, verifier or stage with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (an object around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.

use std::path::PathBuf;
use std::sync::Arc;

mod decorators;

use decorators::{MSigner, MStage, MVerifier};
use fs_kernel_signing::conformance::SinglePurpose;
use fs_kernel_signing::conformance::{ConformanceFixture, run_conformance};
use fs_kernel_signing::fake::{FakeSigner, FakeSigning, FakeVerifier};
use fs_kernel_signing::{
    KeyRef, Purpose, SignError, SignRequest, Signature, Signer, Stage, Staged, Verifier,
};

/// The ways to break the objects under test, each with the rule that must catch it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fault {
    None,
    VerifyIgnoresDigest,
    AnySignatureAccepted,
    UnknownKeyAccepted,
    RevokedKeyAccepted,
    ExpiryIgnored,
    PanicOnEmptySignature,
    MissingSignatureAccepted,
    ReadErrorAccepted,
    ProofForOtherDigest,
    ProofForOtherPurpose,
    ProofWithOtherFingerprint,
    SignatureNotBoundToFile,
    SignerSignsUnknownKey,
    SignerIgnoresDigest,
    SignerChangesArtifact,
    DownSignerSigns,
    PublicKeyOfUnknownKey,
    StageHandsOutAnything,
    VerifierIgnoresPurpose,
    MissingPurposeAccepted,
    SignerDropsPurpose,
    ReadsUnhashedArea,
    AnyPurposeNotationAccepted,
    SubkeyNotMappedToPrimary,
    ExpiredAsInvalid,
    SinglePurposeSignerAcceptsAny,
}

/// The rule (prefix) that must fail for each fault.
fn caught_by(fault: Fault) -> &'static str {
    match fault {
        Fault::None => unreachable!("the unbroken fake has no failing rule"),
        Fault::VerifyIgnoresDigest => "tamper: the first byte of the file changed",
        Fault::AnySignatureAccepted => "tamper: a changed byte of the signature",
        Fault::UnknownKeyAccepted => "verify: a key the verifier does not trust",
        Fault::RevokedKeyAccepted => "verify: a revoked key",
        Fault::ExpiryIgnored => "time: a proof after its end",
        Fault::PanicOnEmptySignature => "tamper: a cut, an extended and an empty signature",
        Fault::MissingSignatureAccepted => "tamper: no signature delivered",
        Fault::ReadErrorAccepted => "malformed: a file that is not there",
        Fault::ProofForOtherDigest => "verify: the proof carries the hash",
        Fault::ProofForOtherPurpose => "verify: the proof carries the purpose of the request",
        Fault::ProofWithOtherFingerprint => "verify: the proof's fingerprint",
        Fault::SignatureNotBoundToFile => "replay: the signature of one file on another file",
        Fault::SignerSignsUnknownKey => "sign: an unknown key is UnknownKey",
        Fault::SignerIgnoresDigest => "sign: a file that does not have the hash",
        Fault::SignerChangesArtifact => "sign: a detached signature leaves the artifact unchanged",
        Fault::DownSignerSigns => "sign: a signer that cannot sign",
        Fault::PublicKeyOfUnknownKey => "public_key: an unknown key is UnknownKey",
        Fault::StageHandsOutAnything => {
            "stage: nothing is ever handed out under the hash of another proof"
        }
        Fault::VerifierIgnoresPurpose => {
            "purpose: a signature made for one purpose is WrongPurpose for every other"
        }
        Fault::MissingPurposeAccepted => "purpose: a signature without a purpose is WrongPurpose",
        Fault::SignerDropsPurpose => {
            "purpose: a signature verifies for the purpose it was made for"
        }
        Fault::ReadsUnhashedArea => "purpose: a purpose outside the signed part is ignored",
        Fault::AnyPurposeNotationAccepted => "purpose: exactly one purpose is signed",
        Fault::SubkeyNotMappedToPrimary => "verify: the proof's fingerprint is the PRIMARY key's",
        Fault::ExpiredAsInvalid => "time: a proof after its end is Expired",
        Fault::SinglePurposeSignerAcceptsAny => {
            "purpose: a signer refuses a purpose its kind cannot carry"
        }
    }
}

const ALL: [Fault; 26] = [
    Fault::VerifyIgnoresDigest,
    Fault::AnySignatureAccepted,
    Fault::UnknownKeyAccepted,
    Fault::RevokedKeyAccepted,
    Fault::ExpiryIgnored,
    Fault::PanicOnEmptySignature,
    Fault::MissingSignatureAccepted,
    Fault::ReadErrorAccepted,
    Fault::ProofForOtherDigest,
    Fault::ProofForOtherPurpose,
    Fault::ProofWithOtherFingerprint,
    Fault::SignatureNotBoundToFile,
    Fault::SignerSignsUnknownKey,
    Fault::SignerIgnoresDigest,
    Fault::SignerChangesArtifact,
    Fault::DownSignerSigns,
    Fault::PublicKeyOfUnknownKey,
    Fault::StageHandsOutAnything,
    Fault::VerifierIgnoresPurpose,
    Fault::MissingPurposeAccepted,
    Fault::SignerDropsPurpose,
    Fault::ReadsUnhashedArea,
    Fault::AnyPurposeNotationAccepted,
    Fault::SubkeyNotMappedToPrimary,
    Fault::ExpiredAsInvalid,
    Fault::SinglePurposeSignerAcceptsAny,
];

struct Mutant {
    inner: FakeSigning,
    fault: Fault,
}

impl ConformanceFixture for Mutant {
    fn signer(&self) -> Box<dyn Signer> {
        Box::new(MSigner {
            inner: FakeSigner::new(&["release", "other", "revoked"]),
            fault: self.fault,
        })
    }

    fn verifier(&self) -> Box<dyn Verifier> {
        let revoked: &[&str] = if matches!(self.fault, Fault::RevokedKeyAccepted) {
            &[]
        } else {
            &["revoked"]
        };
        Box::new(MVerifier {
            inner: FakeVerifier::new(&["release", "revoked"], revoked),
            fault: self.fault,
        })
    }

    fn stage(&self) -> Box<dyn Stage> {
        self.inner.stage()
    }

    fn workdir(&self) -> PathBuf {
        self.inner.workdir()
    }

    fn key(&self) -> KeyRef {
        self.inner.key()
    }

    fn other_key(&self) -> Option<KeyRef> {
        self.inner.other_key()
    }

    fn revoked_key(&self) -> Option<KeyRef> {
        self.inner.revoked_key()
    }

    fn unreachable_signer(&self) -> Option<Box<dyn Signer>> {
        if matches!(self.fault, Fault::DownSignerSigns) {
            return Some(self.signer());
        }
        self.inner.unreachable_signer()
    }

    fn sign_until(
        &self,
        request: &SignRequest<'_>,
        until: u64,
    ) -> Option<Result<Signature, SignError>> {
        self.inner.sign_until(request, until)
    }

    fn sign_naming(
        &self,
        request: &SignRequest<'_>,
        purposes: &[Purpose],
    ) -> Option<Result<Signature, SignError>> {
        self.inner.sign_naming(request, purposes)
    }

    fn with_purpose_changed(&self, signature: &[u8], to: &Purpose) -> Option<Vec<u8>> {
        self.inner.with_purpose_changed(signature, to)
    }

    fn with_unhashed_purpose(&self, signature: &[u8], purpose: &Purpose) -> Option<Vec<u8>> {
        self.inner.with_unhashed_purpose(signature, purpose)
    }

    fn single_purpose(&self) -> Option<SinglePurpose> {
        let one = self.inner.single_purpose()?;
        if matches!(self.fault, Fault::SinglePurposeSignerAcceptsAny) {
            let signer = FakeSigner::new(&["release", "other", "revoked"]);
            return Some(SinglePurpose {
                signer: Box::new(signer),
                ..one
            });
        }
        Some(one)
    }

    fn stage_holding(&self, held: &[Arc<Staged>]) -> Option<Box<dyn Stage>> {
        let inner = self.inner.stage_holding(held)?;
        let any = matches!(self.fault, Fault::StageHandsOutAnything).then(|| held[0].clone());
        Some(Box::new(MStage { inner, any }))
    }
}

fn mutant(fault: Fault) -> Mutant {
    Mutant {
        inner: FakeSigning::new(env!("CARGO_TARGET_TMPDIR")),
        fault,
    }
}

#[test]
fn the_unbroken_decorators_pass_every_rule() {
    let report = run_conformance(&mutant(Fault::None));
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
}

#[test]
fn every_mutant_is_caught_by_its_named_rule() {
    for fault in ALL {
        let report = run_conformance(&mutant(fault));
        let rule = caught_by(fault);
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} was not caught by `{rule}`: {:#?}",
            report.failures()
        );
    }
}
