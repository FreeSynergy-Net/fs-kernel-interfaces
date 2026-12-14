//! The shared hooks of a conformance fixture (the clock and the seat) and the one `Report` every kit returns.
//!
//! Pattern: Template Method (a fixture extends these small traits; each hook has a default that says "cannot", so the
//! rules that need it are skipped, never passed). Every fixture of every contract crate extends them, so the unit
//! of time and the answer are the same everywhere.

mod clock;
mod failure;
mod reason;
mod report;
mod rule_name;
mod seat;
mod supported;

pub use clock::FixtureClock;
pub use failure::Failure;
pub use reason::{EmptyReason, Reason};
pub use report::Report;
pub use rule_name::{EmptyRule, RuleName};
pub use seat::FixtureSeat;
pub use supported::Supported;
