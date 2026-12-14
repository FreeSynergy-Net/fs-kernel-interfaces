//! `FakeSigning`: a signer, a verifier and a stage in memory, for tests of the callers and as the reference that passes
//! every conformance rule.
//!
//! Pattern: Fake (test double) behind the traits `Signer`, `Verifier` and `Stage`. Deviation from a real kind: the
//! "signature" is a keyed SHA-256 over the artifact hash (a toy, never a security tool), and the keys are names.
//!
//! Files (each <= 300 lines): `wire.rs` (the signature text), `signer.rs`, `verifier.rs`, `stage.rs`, `fixture.rs`
//! (the fake as its own conformance fixture).

mod fixture;
mod signer;
mod stage;
mod verifier;
mod wire;

pub use fixture::FakeSigning;
pub use signer::FakeSigner;
pub use stage::FakeStage;
pub use verifier::FakeVerifier;

/// The kind the fake signs and verifies: a detached signature file.
pub(crate) const KIND: &str = "fake-detached";
