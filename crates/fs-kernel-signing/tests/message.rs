//! The rules of the bytes kind (`MessageVerifier`) against the fake, and mutants of the fake that must turn them red.
//!
//! Pattern: Decorator (an object around the fake that breaks ONE rule). Red when the fake breaks a rule, or when the
//! rules stop noticing a broken one.

use fs_kernel_registry::Keyed;
use fs_kernel_signing::conformance::{MessageFixture, run_message_conformance};
use fs_kernel_signing::fake::{FakeMessageSigning, FakeMessageVerifier};
use fs_kernel_signing::{
    MessageKey, MessageRequest, MessageVerified, MessageVerifier, MessageVerifyError,
};

#[test]
fn the_fake_passes_every_rule_of_the_bytes_kind() {
    let report = run_message_conformance(&FakeMessageSigning);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 14,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
}

#[test]
fn a_proof_never_carries_the_kind_none() {
    struct NoneKind;
    impl Keyed for NoneKind {
        fn key(&self) -> &'static str {
            "none"
        }
    }
    impl MessageVerifier for NoneKind {
        fn accepts_key(&self, _: &MessageKey) -> bool {
            true
        }
        fn verify(&self, r: &MessageRequest<'_>) -> Result<MessageVerified, MessageVerifyError> {
            MessageVerified::by(self, r.key.clone()).ok_or(MessageVerifyError::Invalid)
        }
    }
    let key = MessageKey::from_bytes(&[1; 32]);
    assert!(MessageVerified::by(&NoneKind, key).is_none());
}

#[derive(Clone, Copy, Debug)]
enum Fault {
    AcceptsAnything,
    IgnoresMessage,
    IgnoresKey,
    PanicsOnEmptySignature,
    AcceptsWeakKey,
    WeakKeyNotBadKey,
}

struct Mutant(Fault);

impl Keyed for Mutant {
    fn key(&self) -> &str {
        FakeMessageVerifier.key()
    }
}

impl MessageVerifier for Mutant {
    fn accepts_key(&self, key: &MessageKey) -> bool {
        matches!(self.0, Fault::AcceptsWeakKey) || FakeMessageVerifier.accepts_key(key)
    }

    fn verify(&self, r: &MessageRequest<'_>) -> Result<MessageVerified, MessageVerifyError> {
        let fake = FakeMessageVerifier;
        let signed_for_other =
            |message: &[u8]| fake.verify(&MessageRequest::new(message, r.signature, r.key));
        match self.0 {
            Fault::AcceptsAnything => {
                MessageVerified::by(self, r.key.clone()).ok_or(MessageVerifyError::Invalid)
            }
            Fault::IgnoresMessage => {
                // Checks the signature against the empty message only.
                let good = fake
                    .verify(&MessageRequest::new(&[], r.signature, r.key))
                    .is_ok();
                if good || fake.verify(r).is_ok() {
                    MessageVerified::by(self, r.key.clone()).ok_or(MessageVerifyError::Invalid)
                } else {
                    Err(MessageVerifyError::Invalid)
                }
            }
            Fault::IgnoresKey => {
                // Any usable key counts: the signature of one key passes for another.
                let own = MessageKey::from_bytes(&[7; 32]);
                let other = MessageKey::from_bytes(&[9; 32]);
                let fits = [own, other].iter().any(|k| {
                    fake.verify(&MessageRequest::new(r.message, r.signature, k))
                        .is_ok()
                });
                if fits && fake.accepts_key(r.key) {
                    MessageVerified::by(self, r.key.clone()).ok_or(MessageVerifyError::Invalid)
                } else {
                    signed_for_other(r.message)
                }
            }
            Fault::PanicsOnEmptySignature => {
                assert!(!r.signature.is_empty(), "empty signature");
                fake.verify(r)
            }
            Fault::AcceptsWeakKey => {
                let weak_ok = r.key.as_bytes().iter().all(|b| *b == 0);
                if weak_ok {
                    MessageVerified::by(self, r.key.clone()).ok_or(MessageVerifyError::Invalid)
                } else {
                    fake.verify(r)
                }
            }
            Fault::WeakKeyNotBadKey => fake.verify(r).map_err(|_| MessageVerifyError::Invalid),
        }
    }
}

struct MutantFixture(Fault);

impl MessageFixture for MutantFixture {
    fn verifier(&self) -> Box<dyn MessageVerifier> {
        Box::new(Mutant(self.0))
    }
    fn key(&self) -> MessageKey {
        FakeMessageSigning.key()
    }
    fn signature_of(&self, key: &MessageKey, message: &[u8]) -> Option<Vec<u8>> {
        FakeMessageSigning.signature_of(key, message)
    }
    fn other_key(&self) -> Option<MessageKey> {
        FakeMessageSigning.other_key()
    }
    fn unusable_key(&self) -> Option<MessageKey> {
        FakeMessageSigning.unusable_key()
    }
}

#[test]
fn every_broken_verifier_is_caught() {
    for fault in [
        Fault::AcceptsAnything,
        Fault::IgnoresMessage,
        Fault::IgnoresKey,
        Fault::PanicsOnEmptySignature,
        Fault::AcceptsWeakKey,
        Fault::WeakKeyNotBadKey,
    ] {
        let report = run_message_conformance(&MutantFixture(fault));
        assert!(
            !report.failures().is_empty(),
            "the rules did not notice {fault:?}"
        );
    }
}
