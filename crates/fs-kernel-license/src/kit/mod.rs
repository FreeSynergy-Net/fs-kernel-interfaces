//! The conformance kit of the license standard: ONE suite, run over every table of known licenses.
//!
//! An implementor (the data of LC-2, or a test's own rows) writes a [`Fixture`] (its table and a context) and runs
//! [`LicenseSuite`] with [`run`]. The rows:
//!
//! | row | id | holds when |
//! |---|---|---|
//! | L1 | [`ROUND_TRIP`] | an expression prints as written and reads again |
//! | L2 | [`REFUSES_BROKEN`] | `MIT OR` and the empty text are refused with a named problem |
//! | L3 | [`UNSTATED`] | an unstated license allows no action, except keeping it private where its row says so |
//! | L4 | [`CHOICE`] | `OR` without a recorded choice is not-yet; with it, the license answers as the chosen one |
//! | L5 | [`AND_UNION`] | `AND` keeps the duties and the prohibitions of both |
//! | L6 | [`MISSING_FACT`] | a fact the context lacks is a not-yet, never a yes |
//! | L7 | [`DETERMINISTIC`] | the same ask gives the same ruling |
//! | L8 | [`CONTAINMENT`] | an accepted export never grants more, nor keeps fewer duties, than its source; CC-BY is not exportable as CC0 |
//! | L9 | [`OVERRIDE`] | a personal override never reaches the export path; a passed-on one does |
//! | L10 | [`DUTIES`] | every yes (also of a personal override, for all four actions) of CC0, MIT, Apache-2.0, CC-BY-4.0, CC-BY-SA-4.0 and ODbL-1.0 carries the duties its text requires |
//! | L11 | [`FLOOR`] | with no table loaded nothing is allowed |
//! | L12 | [`EXPORT_DUTIES`] | an export keeps the duties of every permission of its source and of a passed-on override |
//! | L13 | [`PROHIBITION`] | a source prohibition under a constraint is not passed over: the export is a not-yet |
//!
//! L3, L4, L7, L8 and L10 need rows of the table under test; a license the table lacks is left out, and when nothing is
//! left the row is a failure (`capability-missing`) unless the run is partial ([`Options::partial`]) or names the row in
//! [`Options::skip`]: the opt-out stands in the implementor's test.
//!
//! Pattern: Template Method (the frame of `fs-kernel-types-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `kit`.

mod code;
mod export_duty_rows;
mod export_rows;
mod facts;
mod fixture;
mod local_rows;
mod parse_rows;
mod suite;
mod table_rows;

pub use code::KitCode;
pub use export_duty_rows::{EXPORT_DUTIES, PROHIBITION};
pub use export_rows::{CONTAINMENT, OVERRIDE};
pub use fixture::Fixture;
pub use fs_kernel_types_conformance::{Need, Options, Report, RuleId, run};
pub use local_rows::{AND_UNION, MISSING_FACT};
pub use parse_rows::{REFUSES_BROKEN, ROUND_TRIP};
pub use suite::LicenseSuite;
pub use table_rows::{CHOICE, DETERMINISTIC, DUTIES, FLOOR, UNSTATED};
