//! The conformance kits of the board ports: one for [`CardSource`](super::CardSource), one for
//! [`ColumnSource`](super::ColumnSource), run by every implementor over `fs-conformance`.
//!
//! Pattern: Template Method (the frame of `fs-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `conformance`.
//!
//! What a green run does NOT show: that `serves` reads nothing, that counts outside the page hide what the cards
//! hide, and that a filter of a source is applied.

// Every row is a check of one signature, whether it waits or not.
#![allow(clippy::unused_async, clippy::needless_pass_by_value)]

mod cards;
mod columns;
mod row;

pub use cards::{CardCase, CardFixture, CardSuite, rows as card_rows};
pub use columns::{ColumnCase, ColumnFixture, ColumnSuite, rows as column_rows};
