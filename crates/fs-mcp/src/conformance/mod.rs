//! The conformance kits of [`RiskSource`](crate::RiskSource) and, with the server, of
//! [`Grants`](crate::serve::Grants) and [`Calls`](crate::serve::Calls). Security part: ONLY rows that fail closed.
//!
//! Pattern: Template Method (the frame of `fs-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `conformance`.
//!
//! NOT shown by a green run: that a release or a mark is right in substance, what `Calls` does with a tool it DOES
//! have (whose name is on the call), and anything about the server that asks these objects.

// Every row is a check of one signature.
#![allow(clippy::unused_async, clippy::needless_pass_by_value)]

#[cfg(feature = "generated")]
mod calls;
#[cfg(feature = "generated")]
mod grants;
mod risk;
mod row;

#[cfg(feature = "generated")]
pub use calls::{CallsFixture, CallsSuite, rows as calls_rows};
#[cfg(feature = "generated")]
pub use grants::{GrantsFixture, GrantsSuite, Release, rows as grants_rows};
pub use risk::{RiskCase, RiskFixture, RiskSuite, rows as risk_rows};
