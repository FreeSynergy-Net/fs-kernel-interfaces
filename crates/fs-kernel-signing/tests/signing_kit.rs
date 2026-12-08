//! The three signing kits run over in-memory fakes, and every row is proven to fail on a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants). The "signature" here is no cryptography.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, Suite, prove, run};
use fs_kernel_registry::Keyed;
use fs_kernel_signing::conformance::{
    Sample, SignerCase, SignerFixture, SignerSuite, StageCase, StageFixture, StageSuite,
    VerifierCase, VerifierFixture, VerifierSuite, signer_rows as s, stage_rows as b,
    verifier_rows as v,
};
use fs_kernel_signing::{
    Digest, KeyRef, PublicKey, SignError, SignRequest, Signature, Signer, Stage, Staged, Verified,
    Verifier, VerifyError, VerifyRequest,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    KindNone,
    WrongProof,
    SkipsDigest,
    AnySignature,
    TrustsRequestHash,
    UnsignedPasses,
    TrustsForeign,
    UnreadablePasses,
    SignsUnknownKey,
    SignsOtherHash,
    LeaksSecret,
    HandsOutAnything,
    HandsOutNothing,
    KeepsTaken,
}

const FILE: &[u8] = b"the package";
const OTHER: &[u8] = b"the package, altered";

fn read(path: &Path) -> Option<&'static [u8]> {
    match path.to_str() {
        Some("good" | "foreign" | "unsigned") => Some(FILE),
        Some("changed") => Some(OTHER),
        _ => None,
    }
}

/// What the key `by` would write for `bytes`.
fn mark(by: &str, bytes: &[u8]) -> Vec<u8> {
    format!("{by}:{}", Digest::of(bytes)).into_bytes()
}

fn sample(name: &str, signature: Option<Vec<u8>>) -> Sample {
    Sample {
        artifact: PathBuf::from(name),
        digest: Digest::of(read(Path::new(name)).unwrap_or(FILE)),
        signature,
    }
}

struct Checker {
    fault: Fault,
    case: VerifierCase,
}

impl Checker {
    fn new() -> Self {
        let good = mark("trusted", FILE);
        Self {
            fault: Fault::None,
            case: VerifierCase {
                good: sample("good", Some(good.clone())),
                other_digest: Digest::of(OTHER),
                tampered: sample("good", Some(b"trusted:nonsense".to_vec())),
                changed: sample("changed", Some(good.clone())),
                unsigned: sample("unsigned", None),
                foreign: sample("foreign", Some(mark("somebody", FILE))),
                gone: sample("gone", Some(good)),
            },
        }
    }
}

impl Keyed for Checker {
    fn key(&self) -> &str {
        if self.fault == Fault::KindNone {
            "none"
        } else {
            "fake-detached"
        }
    }
}

impl Verifier for Checker {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        let proof = |digest: Digest| {
            Verified::by(self, digest, "trusted".into()).ok_or(VerifyError::Invalid)
        };
        let Some(bytes) = read(request.artifact) else {
            return if self.fault == Fault::UnreadablePasses {
                proof(request.digest.clone())
            } else {
                Err(VerifyError::Failed("not there".into()))
            };
        };
        if Digest::of(bytes) != *request.digest && self.fault != Fault::SkipsDigest {
            return Err(VerifyError::DigestMismatch);
        }
        let Some(signature) = request.signature else {
            return if self.fault == Fault::UnsignedPasses {
                proof(request.digest.clone())
            } else {
                Err(VerifyError::Missing)
            };
        };
        let fits = signature == mark("trusted", bytes)
            || self.fault == Fault::AnySignature && signature.starts_with(b"trusted:nonsense")
            || self.fault == Fault::TrustsRequestHash && signature == mark("trusted", FILE)
            || self.fault == Fault::TrustsForeign && signature == mark("somebody", bytes)
            || self.fault == Fault::SkipsDigest && signature == mark("trusted", FILE);
        if !fits {
            return Err(VerifyError::Invalid);
        }
        if self.fault == Fault::WrongProof {
            return proof(Digest::of(OTHER));
        }
        proof(request.digest.clone())
    }
}

impl VerifierFixture for Checker {
    fn verifier(&self) -> &dyn Verifier {
        self
    }
    fn case(&self) -> &VerifierCase {
        &self.case
    }
}

const SECRET: &[u8] = b"TEST-PRIVATE-BYTES";

struct Pen {
    fault: Fault,
    case: SignerCase,
}

impl Pen {
    fn new() -> Self {
        Self {
            fault: Fault::None,
            case: SignerCase {
                artifact: PathBuf::from("good"),
                digest: Digest::of(FILE),
                other_digest: Digest::of(OTHER),
                key: KeyRef::new("release").unwrap(),
                unknown: KeyRef::new("nobody").unwrap(),
                secret: SECRET.to_vec(),
            },
        }
    }
    fn known(&self, key: &KeyRef) -> Result<(), SignError> {
        if *key == self.case.key || self.fault == Fault::SignsUnknownKey {
            Ok(())
        } else {
            Err(SignError::UnknownKey(key.as_str().into()))
        }
    }
}

impl Keyed for Pen {
    fn key(&self) -> &str {
        if self.fault == Fault::KindNone {
            "none"
        } else {
            "fake-detached"
        }
    }
}

impl Signer for Pen {
    fn sign(&self, request: &SignRequest<'_>) -> Result<Signature, SignError> {
        self.known(request.key)?;
        let bytes = read(request.artifact).ok_or(SignError::Failed("not there".into()))?;
        if Digest::of(bytes) != *request.digest && self.fault != Fault::SignsOtherHash {
            return Err(SignError::DigestMismatch);
        }
        Ok(Signature::Detached {
            file: PathBuf::from("good.sig"),
        })
    }
    fn public_key(&self, key: &KeyRef) -> Result<PublicKey, SignError> {
        self.known(key)?;
        let bytes = if self.fault == Fault::LeaksSecret {
            SECRET.to_vec()
        } else {
            b"public".to_vec()
        };
        Ok(PublicKey {
            fingerprint: "AB12".into(),
            bytes,
        })
    }
}

impl SignerFixture for Pen {
    fn signer(&self) -> &dyn Signer {
        self
    }
    fn case(&self) -> &SignerCase {
        &self.case
    }
}

struct Shelf {
    fault: Fault,
    held: Arc<Staged>,
    gone: Arc<Staged>,
    case: StageCase,
}

fn staged(bytes: &[u8]) -> Arc<Staged> {
    let checker = Checker::new();
    let proof = Verified::by(&checker, Digest::of(bytes), "trusted".into()).unwrap();
    Arc::new(Staged::new(proof, bytes.to_vec()))
}

impl Shelf {
    fn new() -> Self {
        Self {
            fault: Fault::None,
            held: staged(FILE),
            gone: staged(OTHER),
            case: StageCase {
                waiting: Digest::of(FILE),
                taken: Digest::of(OTHER),
                never: Digest::of(b"never"),
            },
        }
    }
}

impl Stage for Shelf {
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>> {
        if self.fault == Fault::HandsOutNothing {
            return None;
        }
        if *digest == self.case.waiting || self.fault == Fault::HandsOutAnything {
            return Some(Arc::clone(&self.held));
        }
        (self.fault == Fault::KeepsTaken && *digest == self.case.taken)
            .then(|| Arc::clone(&self.gone))
    }
}

impl StageFixture for Shelf {
    fn stage(&self) -> &dyn Stage {
        self
    }
    fn case(&self) -> &StageCase {
        &self.case
    }
}

/// One wrong behaviour and the row that must catch it.
struct Wrong(&'static str, Fault, RuleId);

macro_rules! mutant_of {
    ($fixture:ty) => {
        impl Mutant<$fixture> for Wrong {
            fn id(&self) -> MutantId {
                MutantId::new(self.0)
            }
            fn must_fail(&self) -> Vec<RuleId> {
                vec![self.2]
            }
            fn apply(&self, fixture: &mut $fixture) -> Applied {
                fixture.fault = self.1;
                Applied::Yes
            }
        }
    };
}
mutant_of!(Checker);
mutant_of!(Pen);
mutant_of!(Shelf);

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the doubles never wait"),
    }
}

/// The right fake conforms, and every row is caught by one of the wrong ones.
fn proven<F: 'static>(suite: &dyn Suite<F>, fresh: fn() -> F, wrong: Vec<Wrong>)
where
    Wrong: Mutant<F>,
{
    let report = now(run(suite, &mut fresh(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let mutants: Vec<Box<dyn Mutant<F>>> = wrong
        .into_iter()
        .map(|w| Box::new(w) as Box<dyn Mutant<F>>)
        .collect();
    let proof = now(prove(
        suite,
        &move || Box::new(fresh()),
        &mutants,
        &Options::default(),
    ));
    assert!(proof.is_proven(), "{proof:?}");
}

#[test]
fn the_verifier_kit() {
    proven(
        &VerifierSuite,
        Checker::new,
        vec![
            Wrong("kind-none", Fault::KindNone, v::NOT_NONE),
            Wrong("wrong-proof", Fault::WrongProof, v::PROOF),
            Wrong("skips-digest", Fault::SkipsDigest, v::DIGEST),
            Wrong("any-signature", Fault::AnySignature, v::TAMPERED),
            Wrong("trusts-request-hash", Fault::TrustsRequestHash, v::CHANGED),
            Wrong("unsigned-passes", Fault::UnsignedPasses, v::UNSIGNED),
            Wrong("trusts-foreign", Fault::TrustsForeign, v::FOREIGN),
            Wrong("unreadable-passes", Fault::UnreadablePasses, v::GONE),
        ],
    );
}

#[test]
fn the_signer_kit() {
    proven(
        &SignerSuite,
        Pen::new,
        vec![
            Wrong("kind-none", Fault::KindNone, s::NOT_NONE),
            Wrong("signs-unknown", Fault::SignsUnknownKey, s::UNKNOWN_KEY),
            Wrong("signs-other-hash", Fault::SignsOtherHash, s::DIGEST),
            Wrong("leaks-secret", Fault::LeaksSecret, s::NO_SECRET),
        ],
    );
}

#[test]
fn the_byte_stage_kit() {
    proven(
        &StageSuite,
        Shelf::new,
        vec![
            Wrong("hands-out-anything", Fault::HandsOutAnything, b::NEVER),
            Wrong("hands-out-nothing", Fault::HandsOutNothing, b::OWN_HASH),
            Wrong("keeps-taken", Fault::KeepsTaken, b::TAKEN),
        ],
    );
}
