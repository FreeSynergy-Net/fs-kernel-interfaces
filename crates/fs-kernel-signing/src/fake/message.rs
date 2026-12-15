//! The fake bytes kind: a verifier and the signing for it, as one fixture of the rules of [`MessageVerifier`].
//!
//! Pattern: Fake (test double) behind [`MessageVerifier`]. Deviation from a real key type: the "signature" is SHA-256
//! over the key, the length of the message and the message (a toy: anyone who knows the public key can forge it, so it is
//! never a security tool). A key is usable when it has 32 bytes and not all of them are zero (the analogue of a weak key).

use fs_kernel_registry::Keyed;

use crate::conformance::MessageFixture;
use crate::{
    Digest, MessageKey, MessageRequest, MessageVerified, MessageVerifier, MessageVerifyError,
};

/// The key type the fake verifies.
pub(crate) const MESSAGE_KIND: &str = "fake-message";

fn usable(key: &MessageKey) -> bool {
    let bytes = key.as_bytes();
    bytes.len() == 32 && bytes.iter().any(|b| *b != 0)
}

fn toy_signature(key: &MessageKey, message: &[u8]) -> Vec<u8> {
    let mut input = key.as_bytes().to_vec();
    input.extend_from_slice(&(message.len() as u64).to_be_bytes());
    input.extend_from_slice(message);
    Digest::of(&input).as_str().as_bytes().to_vec()
}

/// The fake verifier of the key type `fake-message`.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeMessageVerifier;

impl Keyed for FakeMessageVerifier {
    fn key(&self) -> &str {
        MESSAGE_KIND
    }
}

impl MessageVerifier for FakeMessageVerifier {
    fn accepts_key(&self, key: &MessageKey) -> bool {
        usable(key)
    }

    fn verify(&self, request: &MessageRequest<'_>) -> Result<MessageVerified, MessageVerifyError> {
        if !self.accepts_key(request.key) {
            return Err(MessageVerifyError::BadKey);
        }
        if toy_signature(request.key, request.message) != request.signature {
            return Err(MessageVerifyError::Invalid);
        }
        MessageVerified::by(self, request.key.clone()).ok_or(MessageVerifyError::Invalid)
    }
}

/// The fake as its own fixture: the verifier, two usable keys and one that is not.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeMessageSigning;

impl MessageFixture for FakeMessageSigning {
    fn verifier(&self) -> Box<dyn MessageVerifier> {
        Box::new(FakeMessageVerifier)
    }

    fn key(&self) -> MessageKey {
        MessageKey::from_bytes(&[7; 32])
    }

    fn signature_of(&self, key: &MessageKey, message: &[u8]) -> Option<Vec<u8>> {
        usable(key).then(|| toy_signature(key, message))
    }

    fn other_key(&self) -> Option<MessageKey> {
        Some(MessageKey::from_bytes(&[9; 32]))
    }

    fn unusable_key(&self) -> Option<MessageKey> {
        Some(MessageKey::from_bytes(&[0; 32]))
    }
}
