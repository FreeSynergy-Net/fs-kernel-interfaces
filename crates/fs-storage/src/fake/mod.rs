//! `FakeStorage`: an in-memory provider with the sample tree, for frontends and the conformance rules.
//!
//! Pattern: Fake (a real, small implementation of the trait; faults are switchable for the mutant tests).

mod access;
mod blobs;
mod blobs_impl;
mod digest;
mod facts;
mod faults;
mod local;
mod moving;
mod naive;
mod place;
mod provider_impl;
mod read;
mod replace;
mod sample;
mod scope;
mod state;
mod trash;
mod write;

pub use blobs::{BlobFault, FakeBlobs, blob_rules_for};
pub use faults::{ALL_FAULTS, rules_for};
pub use local::FakeLocal;
pub use sample::{GROUP_NAME, Sample, sample};
pub use state::{FakeStorage, Fault};
