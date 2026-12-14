//! `FakeStage`: an in-memory engine for the tests of the hosts and of the conformance rules.
//!
//! Pattern: Fake (test double) behind the Bridge trait [`crate::Stage`]. Deviation from an engine: nothing is drawn; every labelled
//! node is "in the picture"; signals are queued by the fixture (`cause`), not by a simulation; one page of signals is
//! [`PAGE`] long, so the paging of `signals` can be tested.
//!
//! Files (each <= 300 lines): `check.rs` (the all-or-nothing check of a tree), `stage.rs` (`Stage`), `fixture.rs` (the fake as
//! its own conformance fixture).

mod check;
mod fixture;
mod stage;

pub use fixture::FakeStageFixture;
pub use stage::{FakeStage, PAGE};
