//! The refusing rows of `Verifier`.
//!
//! Pattern: Strategy - each implementor supplies its verifier and its samples behind [`VerifierFixture`].

use std::path::PathBuf;

use fs_conformance::{Rule, Suite, SuiteId};

use super::row::{Checked, hold, row};
use crate::{Digest, SignatureKind, Verified, Verifier, VerifyError, VerifyRequest};

/// One file as it would be handed to a verifier.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The file.
    pub artifact: PathBuf,
    /// The hash the description names.
    pub digest: Digest,
    /// The detached signature; `None` when none was delivered or the kind embeds it.
    pub signature: Option<Vec<u8>>,
}

impl Sample {
    fn ask(&self, verifier: &dyn Verifier) -> Result<Verified, VerifyError> {
        let request = VerifyRequest::new(&self.artifact, &self.digest);
        let request = match &self.signature {
            Some(signature) => request.with_signature(signature),
            None => request,
        };
        verifier.verify(&request)
    }
}

/// The samples. Only `good` may be accepted.
#[derive(Clone, Debug)]
pub struct VerifierCase {
    /// Signed by a trusted key.
    pub good: Sample,
    /// A hash that is not the one of `good`.
    pub other_digest: Digest,
    /// `good` with an altered signature.
    pub tampered: Sample,
    /// An altered file under its own, right hash, with the signature of `good`.
    pub changed: Sample,
    /// A file without any signature.
    pub unsigned: Sample,
    /// Signed correctly by a key that is not trusted.
    pub foreign: Sample,
    /// A file that is not there.
    pub gone: Sample,
}

/// Pattern: Strategy - one implementor of [`Verifier`], as the kit sees it.
pub trait VerifierFixture {
    /// The verifier.
    fn verifier(&self) -> &dyn Verifier;
    /// The samples.
    fn case(&self) -> &VerifierCase;
}

pub mod rows {
    //! The ids of the rows of [`VerifierSuite`](super::VerifierSuite).
    use fs_conformance::RuleId;
    /// No verifier stands under the kind `none`.
    pub const NOT_NONE: RuleId = RuleId::new("verifier.not-none");
    /// The proof of the good file names that file; without it the refusals below prove nothing.
    pub const PROOF: RuleId = RuleId::new("verifier.proof-names-the-file");
    /// Another hash is refused as such.
    pub const DIGEST: RuleId = RuleId::new("verifier.refuses-other-hash");
    /// An altered signature is refused.
    pub const TAMPERED: RuleId = RuleId::new("verifier.refuses-tampered");
    /// An altered file is refused although its hash is right.
    pub const CHANGED: RuleId = RuleId::new("verifier.refuses-changed-file");
    /// A file without a signature is refused.
    pub const UNSIGNED: RuleId = RuleId::new("verifier.refuses-unsigned");
    /// An untrusted key is refused.
    pub const FOREIGN: RuleId = RuleId::new("verifier.refuses-foreign-key");
    /// A file that cannot be read is refused.
    pub const GONE: RuleId = RuleId::new("verifier.refuses-unreadable");
}
use rows::{CHANGED, DIGEST, FOREIGN, GONE, NOT_NONE, PROOF, TAMPERED, UNSIGNED};

fn not_none<F: VerifierFixture>(f: &mut F) -> Checked {
    hold(
        f.verifier().key() != SignatureKind::NONE,
        "a verifier for no signature",
    )
}

fn proof<F: VerifierFixture>(f: &mut F) -> Checked {
    let good = &f.case().good;
    let proof = good
        .ask(f.verifier())
        .map_err(|_| "the good file is refused")?;
    hold(
        proof.digest() == &good.digest && proof.kind() == f.verifier().key(),
        "the proof names another file or kind",
    )
}

fn digest<F: VerifierFixture>(f: &mut F) -> Checked {
    let mut sample = f.case().good.clone();
    sample.digest = f.case().other_digest.clone();
    hold(
        sample.ask(f.verifier()) == Err(VerifyError::DigestMismatch),
        "another hash is not DigestMismatch",
    )
}

fn refused(f: &dyn VerifierFixture, sample: &Sample) -> Checked {
    hold(sample.ask(f.verifier()).is_err(), "accepted")
}

fn tampered<F: VerifierFixture>(f: &mut F) -> Checked {
    refused(f, &f.case().tampered)
}

fn changed<F: VerifierFixture>(f: &mut F) -> Checked {
    refused(f, &f.case().changed)
}

fn unsigned<F: VerifierFixture>(f: &mut F) -> Checked {
    refused(f, &f.case().unsigned)
}

fn foreign<F: VerifierFixture>(f: &mut F) -> Checked {
    refused(f, &f.case().foreign)
}

fn gone<F: VerifierFixture>(f: &mut F) -> Checked {
    refused(f, &f.case().gone)
}

row!(NotNone, VerifierFixture, NOT_NONE, not_none);
row!(Proof, VerifierFixture, PROOF, proof);
row!(OtherDigest, VerifierFixture, DIGEST, digest);
row!(Tampered, VerifierFixture, TAMPERED, tampered);
row!(Changed, VerifierFixture, CHANGED, changed);
row!(Unsigned, VerifierFixture, UNSIGNED, unsigned);
row!(Foreign, VerifierFixture, FOREIGN, foreign);
row!(Gone, VerifierFixture, GONE, gone);

/// The rows of [`rows`], for every verifier.
#[derive(Clone, Copy, Debug)]
pub struct VerifierSuite;

impl<F: VerifierFixture> Suite<F> for VerifierSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("verifier")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(NotNone),
            Box::new(Proof),
            Box::new(OtherDigest),
            Box::new(Tampered),
            Box::new(Changed),
            Box::new(Unsigned),
            Box::new(Foreign),
            Box::new(Gone),
        ]
    }
}
