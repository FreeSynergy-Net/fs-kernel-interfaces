//! The conformance kits of the two board ports, runnable against any source: [`run_cards`] for [`CardSource`](super::CardSource),
//! [`run_columns`] for [`ColumnSource`](super::ColumnSource). Test equipment: only with the cargo feature `conformance`.
//!
//! Pattern: Template method (a fixed list of rules per port, each one checked against the source under test) + Abstract Factory
//! ([`CardFixture`] and [`ColumnFixture`] make the source and the world it is asked about; each implementation fills them in).
//!
//! One kit per trait. Neither port has a clock or a seat hook: the asker is the `Context` of each call, and the fixture names
//! it in its world, so the fixtures extend nothing of `fs-fixture-kit`. A rule a fixture cannot set up is never passed: the
//! worlds say what they hold, and the kit checks exactly that.
//!
//! What a green run does NOT show: that a source reads the right module (the fixture decides what exists), that the rights of
//! the owner module hold (the door checks those), and anything about the second asker: a fixture with one asker proves
//! "absent for this asker" only.
//!
//! Files (each <= 300 lines): `report.rs`, `fixture.rs`, `rules_cards.rs`, `rules_columns.rs`.

mod fixture;
mod report;
mod rules_cards;
mod rules_columns;

pub use fixture::{CardFixture, CardWorld, ColumnFixture, ColumnWorld};
pub use report::Report;
pub use rules_cards::run_cards;
pub use rules_columns::run_columns;
