//! The conformance kits of `proposals_v1`: one for [`ProposalSource`](crate::proposals_v1::ProposalSource), one for
//! [`IntentQuantity`](crate::proposals_v1::IntentQuantity), run by every implementor over `fs-conformance`.
//!
//! Pattern: Template Method (the frame of `fs-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `conformance`.
//!
//! What a green run does NOT show: the transition table of `set_state` (draft 3.3 is not in the crate), the rules of
//! a patch (`NotEnough`, `WrongState` below booked quantities), paging beyond what the samples fill, and
//! serialisation of concurrent bookings.

// Every row is a check of one signature, whether it waits or not.
#![allow(clippy::unused_async, clippy::needless_pass_by_value)]

mod quantity;
mod row;
mod source;
mod source_write;

pub use fs_conformance::{Need, Options, Report, RuleId, prove, run};
pub use quantity::{QuantityCase, QuantityFixture, QuantitySuite, rows as quantity_rows};
pub use source::{SourceCase, SourceFixture, SourceSuite, rows as source_rows};
