//! Pattern: Strategy – the BYTES kind of the reader side: one [`MessageVerifier`] object per key type checks a signature
//! over a message in memory, held in the one registry type under the key type's name. Deviation: it is a sibling of
//! [`Verifier`](crate::Verifier), not a subtype: a file with a hash, a purpose and a clock is another question than "do
//! these bytes fit this public key" (a device proof, a login answer), so the request is another value.

use fs_kernel_registry::Keyed;

use crate::SignatureKind;

/// The public half of one device or person key, as the bytes of the kind's own open format (for Ed25519 the 32 bytes
/// of RFC 8032). Public material only: there is no type for a private key anywhere in this crate. The verifier object
/// judges whether the bytes are a usable key ([`MessageVerifier::accepts_key`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageKey(Vec<u8>);

impl MessageKey {
    /// A key from its public bytes (the edge: a stored key, a wire value). Nothing is judged here.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }

    /// The public bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// What is to be checked: the message exactly as signed, the signature over it, and the public key it must fit.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct MessageRequest<'a> {
    /// The signed bytes. The caller builds them (a fixed encoding of its own); the verifier checks them as given.
    pub message: &'a [u8],
    /// The signature as delivered.
    pub signature: &'a [u8],
    /// The key the signature must fit. The caller picks it from what it trusts; the verifier never looks one up.
    pub key: &'a MessageKey,
}

impl<'a> MessageRequest<'a> {
    /// A request for `message` with `signature` by `key`.
    #[must_use]
    pub fn new(message: &'a [u8], signature: &'a [u8], key: &'a MessageKey) -> Self {
        Self {
            message,
            signature,
            key,
        }
    }
}

/// The proof that a message was checked against a key. Only a [`MessageVerifier`] makes one (through
/// [`MessageVerified::by`]); whoever acts on a device proof asks for this value, so "act unchecked" does not type-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageVerified {
    kind: String,
    key: MessageKey,
}

impl MessageVerified {
    /// For verifier objects only: call it after the key was accepted AND the signature fit the message. A reviewer says
    /// NO to any other caller.
    ///
    /// Fails closed: `None` for the kind [`SignatureKind::NONE`] ("no signature" is not a kind of signature).
    #[must_use]
    pub fn by(verifier: &dyn MessageVerifier, key: MessageKey) -> Option<Self> {
        let kind = verifier.key();
        (kind != SignatureKind::NONE).then(|| Self {
            kind: kind.to_owned(),
            key,
        })
    }

    /// The key type that vouched (the key of the verifier object).
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The key the signature fit.
    #[must_use]
    pub fn key(&self) -> &MessageKey {
        &self.key
    }
}

/// Why a message is not trusted. Every case means: do not act, say which case it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MessageVerifyError {
    /// The bytes are not a usable public key of this kind (malformed, wrong length, a weak key the kind refuses).
    BadKey,
    /// The signature does not fit the message and the key (including a signature of the wrong shape).
    Invalid,
}

/// Pattern: Strategy - Checks signatures over bytes of ONE key type. [`Keyed::key`] is the key type's name (`ed25519`); the registry of
/// them is `Registry<dyn MessageVerifier>`, the same shape as that of [`Verifier`](crate::Verifier)s, and a key type
/// without an object in it is refused by the caller, never skipped. Only public keys come in.
///
/// The Ed25519 object (RFC 8032) is NOT in this contract crate: it brings its own dependency (a crate of the
/// `fs-signing-*` family) and must pass [`conformance::run_message_conformance`](crate::conformance::run_message_conformance).
pub trait MessageVerifier: Keyed + Send + Sync {
    /// Whether the bytes are a usable public key of this kind. A key this answers `false` for is [`MessageVerifyError::BadKey`]
    /// in [`Self::verify`], never a `Verified`.
    fn accepts_key(&self, key: &MessageKey) -> bool;

    /// Checks that `request.signature` fits `request.message` exactly, by `request.key`. Fails closed: whatever is not
    /// clearly a yes is an `Err`; it never panics on a short, long or empty signature.
    ///
    /// # Errors
    /// [`MessageVerifyError`]: the key is unusable, or the signature does not fit.
    fn verify(&self, request: &MessageRequest<'_>) -> Result<MessageVerified, MessageVerifyError>;
}
