//! Conformance rules of `fs-kernel-signing`, runnable against any `Signer`, `Verifier` and `Stage` of one detached
//! signature kind (the fake, later the OpenPGP object and the stages of the installers).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the objects under test).
//!
//! Security contract, fail closed: whatever is not clearly a yes is an `Err`; an error never says more than which
//! check failed. `run_conformance` takes a [`ConformanceFixture`]: a signer and a verifier of one kind that agree on
//! their keys, a stage and a directory to write below. A thing a fixture cannot offer makes the rules that need it
//! SKIPPED, never passed. The contract has no clock and no seat (time travels in the request), so the fixture extends
//! neither hook of `fs-kernel-fixture-kit`.
//!
//! A thing the contract does not say is never a yes: whatever is not exactly right is an `Err`. The purpose of a
//! signature (`rules_purpose.rs`), the exact error of an expired proof and the primary key in a proof are rules, not
//! skips; only a hook a fixture cannot offer skips its rules, by name.
//!
//! The BYTES kind ([`MessageVerifier`](crate::MessageVerifier)) has its own rules in `message.rs`
//! (`run_message_conformance`, fixture `MessageFixture`); the fake that passes them is `fake::FakeMessageSigning`.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `rules_sign.rs` (`Signer`),
//! `rules_verify.rs` (the good path, keys, time), `rules_tamper.rs` (changed bytes, malformed input),
//! `rules_stage.rs` (`Stage`), `rules_proof.rs` (the proofs and values), `rules_purpose.rs` (what a signature is for).

mod cx;
mod fixture;
mod message;
mod rules_proof;
mod rules_purpose;
mod rules_sign;
mod rules_stage;
mod rules_tamper;
mod rules_verify;
mod run;

pub use fixture::{ConformanceFixture, SinglePurpose};
pub use fs_kernel_fixture_kit::Report;
pub use message::{MessageFixture, run_message_conformance};
pub use run::run_conformance;
