//! The conformance kits of [`Verifier`](crate::Verifier), [`Signer`](crate::Signer) and the byte
//! [`Stage`](crate::Stage). Security part: ONLY rows that fail closed (what must be refused).
//!
//! Pattern: Template Method (the frame of `fs-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `conformance`.
//!
//! The kits see an object only through its fixture: a sample that is not what its name says proves nothing. NOT shown
//! by a green run: that the signature scheme is sound, expiry and revocation at a time (`VerifyRequest::now`), the
//! bound on what waits in a stage, and that a key never reaches a file, a child process or a log.

// Every row is a check of one signature.
#![allow(clippy::unused_async, clippy::needless_pass_by_value)]

mod row;
mod signer;
mod stage;
mod verifier;

pub use signer::{SignerCase, SignerFixture, SignerSuite, rows as signer_rows};
pub use stage::{StageCase, StageFixture, StageSuite, rows as stage_rows};
pub use verifier::{Sample, VerifierCase, VerifierFixture, VerifierSuite, rows as verifier_rows};
