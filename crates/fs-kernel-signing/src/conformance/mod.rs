//! Conformance rules of `fs-kernel-signing`, runnable against any `Signer`, `Verifier` and `Stage` of one detached
//! signature kind (the fake, later the OpenPGP object and the stages of the installers).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the objects under test).
//!
//! Security contract, fail closed: whatever is not clearly a yes is an `Err`; an error never says more than which
//! check failed. `run_conformance` takes a [`ConformanceFixture`]: a signer and a verifier of one kind that agree on
//! their keys, a stage and a directory to write below. A thing a fixture cannot offer makes the rules that need it
//! SKIPPED, never passed. The contract has no clock and no seat (time travels in the request), so the fixture extends
//! neither hook of `fs-fixture-kit`.
//!
//! Where the contract is silent the kit asks for the weakest answer that is still safe (an `Err`, never a `Yes`) and
//! lists the point as a named skip: a context or domain of a signature, an embedded kind, the exact error of an
//! expired proof.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `rules_sign.rs` (`Signer`),
//! `rules_verify.rs` (the good path, keys, time), `rules_tamper.rs` (changed bytes, malformed input),
//! `rules_stage.rs` (`Stage`), `rules_proof.rs` (the proofs and values).

mod cx;
mod fixture;
mod rules_proof;
mod rules_sign;
mod rules_stage;
mod rules_tamper;
mod rules_verify;
mod run;

pub use fixture::ConformanceFixture;
pub use fs_fixture_kit::Report;
pub use run::run_conformance;
