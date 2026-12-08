//! The conformance kit of the engine port [`Stage`](crate::Stage), run by every engine adapter and every proxy over
//! `fs-conformance`.
//!
//! Pattern: Template Method (the frame of `fs-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `conformance`.
//!
//! The kit reads the stage only through the port: what is there is found out by taking it away. NOT shown by a green
//! run: that anything is drawn right, the place of a moving body, the order among siblings, the paging of signals and
//! the refusals of a proxy (`too_large`, `unavailable`).

// Every row is a check of one signature, whether it waits or not.
#![allow(
    clippy::unused_async,
    clippy::needless_pass_by_value,
    clippy::result_large_err
)]

mod row;
mod rows_changes;
mod rows_show;
mod suite;

pub use suite::{Provoked, StageFixture, StageSuite, rows};
