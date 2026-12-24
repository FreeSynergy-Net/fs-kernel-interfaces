//! The edges of a key name, a kind, and the proof that never carries `none`.

use fs_kernel_registry::Keyed;
use fs_kernel_signing::{
    Digest, Fingerprint, KeyRef, Purpose, SignatureKind, Verified, Verifier, VerifyError,
    VerifyRequest,
};
use fs_kernel_types::contract_name::CheckedName;

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

struct Named(&'static str);

impl Keyed for Named {
    fn key(&self) -> &'static str {
        self.0
    }
}

impl Verifier for Named {
    fn verify(&self, _: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Err(VerifyError::Missing)
    }
}

fn proof_by(verifier: &Named) -> Option<Verified> {
    let purpose = Purpose::parse("package").expect("a purpose");
    let digest = Digest::parse(HEX).expect("a digest");
    let fingerprint = Fingerprint::parse(&"ab".repeat(20)).expect("a fingerprint");
    Verified::by(verifier, &purpose, digest, fingerprint)
}

#[test]
fn a_proof_is_refused_for_the_kind_none_and_made_for_a_real_kind() {
    assert!(proof_by(&Named(SignatureKind::NONE)).is_none());
    let proof = proof_by(&Named("openpgp-detached")).expect("a real kind");
    assert_eq!(proof.digest().as_str(), HEX);
}

#[test]
fn a_key_name_and_a_kind_follow_the_same_rule() {
    let long_ok = "a".repeat(64);
    let too_long = "a".repeat(65);
    for ok in [
        "release",
        "a",
        "0",
        "apple-identity",
        "a-",
        long_ok.as_str(),
    ] {
        assert_eq!(KeyRef::new(ok).expect(ok).as_str(), ok);
        assert_eq!(SignatureKind::new(ok).expect(ok).as_str(), ok);
    }
    for bad in [
        "",
        "-a",
        "-",
        "A",
        "a_b",
        "a b",
        "a.b",
        "é",
        "a\n",
        too_long.as_str(),
    ] {
        assert!(KeyRef::new(bad).is_none(), "{bad:?}");
        assert!(SignatureKind::new(bad).is_none(), "{bad:?}");
    }
}

#[test]
fn the_kind_none_is_a_kind_that_says_so() {
    assert!(SignatureKind::new("none").expect("a name").is_none());
    assert!(!SignatureKind::new("ed25519").expect("a name").is_none());
}
