//! The fake verifier, signer and byte stage of the kit test.
//! Pattern: Fake (test double) with switchable faults. The "signature" here is no cryptography.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::Fault;
use fs_kernel_registry::Keyed;
use fs_kernel_signing::conformance::{
    Sample, SignerCase, SignerFixture, StageCase, StageFixture, VerifierCase, VerifierFixture,
};
use fs_kernel_signing::{
    Digest, KeyRef, PublicKey, SignError, SignRequest, Signature, Signer, Stage, Staged, Verified,
    Verifier, VerifyError, VerifyRequest,
};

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

pub(crate) struct Checker {
    pub(crate) fault: Fault,
    case: VerifierCase,
}

impl Checker {
    pub(crate) fn new() -> Self {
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

pub(crate) struct Pen {
    pub(crate) fault: Fault,
    case: SignerCase,
}

impl Pen {
    pub(crate) fn new() -> Self {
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

pub(crate) struct Shelf {
    pub(crate) fault: Fault,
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
    pub(crate) fn new() -> Self {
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
