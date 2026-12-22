//! Pattern: Strategy – one signer object per signature kind behind [`Signer`]; the caller says "sign this artifact" and never sees a key.
//!
//! The contract `signing`. Who uses it: the build workflow (fs-release) for artifacts, the software catalog for the
//! catalog file. Who implements it: today an object over the CI secrets, later fs-vault, and any community with its
//! own key store. A target or a catalog names a signature KIND and a key REFERENCE; the key itself lives behind the
//! signer object and is never part of a type, a plan or a file of ours.
//!
//! Feature `conformance`: [`conformance`] (the rules every signer, verifier and stage of one detached kind must pass)
//! and [`fake`] (the in-memory implementation that passes them); test equipment, off by default.

#[cfg(feature = "conformance")]
pub mod conformance;
mod digest;
#[cfg(feature = "conformance")]
pub mod fake;
mod fingerprint;
mod key;
mod message;
mod purpose;
mod signer;
mod stage;
mod verifier;

pub use digest::{Digest, DigestError};
pub use fingerprint::{Fingerprint, FingerprintError};
pub use key::{KeyRef, SignatureKind};
pub use message::{
    MessageKey, MessageRequest, MessageVerified, MessageVerifier, MessageVerifyError,
};
pub use purpose::{PURPOSE_NOTATION, Purpose};
pub use signer::{PublicKey, SignError, SignRequest, Signature, Signer};
pub use stage::{Stage, Staged, Unmatched};
pub use verifier::{Verified, Verifier, VerifyError, VerifyRequest};
// `CheckedName` is the trait that parses a `Purpose`.
pub use fs_kernel_types::contract_name::CheckedName;
