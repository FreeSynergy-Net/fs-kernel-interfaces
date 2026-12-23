//! The conformance rules of `fs-kernel-notification`, runnable against any [`Outlet`](crate::Outlet), and the fake that passes them.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the outlet under test). Fail closed: whatever is not
//! clearly the expected answer is a failure, and a panic of the outlet is a failure of the rule.
//!
//! Files: `fixture.rs` (what an implementor offers), `rules.rs` (the rules), `fake.rs` (the fake outlet and its fixture).

mod fake;
mod fixture;
mod rules;

pub use fake::{FakeOutlet, FakeOutletFixture};
pub use fixture::{ObservedOutlet, OutletFixture, Report};
pub use rules::run_outlet_conformance;
