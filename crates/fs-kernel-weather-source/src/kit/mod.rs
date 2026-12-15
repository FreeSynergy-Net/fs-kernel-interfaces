//! The conformance kit of the weather-source standard: ONE suite, run over every source (feature `kit`).
//!
//! An implementor writes a [`Fixture`] (its source and the asks to test it with) and runs [`WeatherSourceSuite`] with [`run`].
//! The rows:
//!
//! | row | id | holds when |
//! |---|---|---|
//! | W2 | [`NAMED`] | the forecast names the source that gave it |
//! | W3 | [`CELL_ECHO`] | the forecast is about the cell asked |
//! | W4 | [`UNITS`] | every reading is a quantity of the vocabulary, in its one unit |
//! | W5 | [`IN_WINDOW`] | every sample lies in the asked window |
//! | W6 | [`FRESH`] | the forecast expires after it is issued |
//! | W7 | [`DETERMINISTIC`] | the same ask gives the same forecast |
//! | W8 | [`OUTSIDE_COVERAGE`] | a cell outside the coverage is refused as out of coverage |
//! | W9 | [`BEYOND_HORIZON`] | a window beyond the horizon is refused as beyond the horizon |
//!
//! W1 is the answer itself: a source that refuses the ask it must answer fails every row with `answer-refused`. W8 and W9 need
//! an edge of the source; a source without one names the row in the options or runs partial: a skipped row is never a passed
//! row. What the types already forbid (unordered samples, a sample with two values of one quantity) is not a row.
//!
//! Pattern: Template Method (the frame of `fs-kernel-types-conformance` runs a fixed list) with one Strategy object per row. It follows the
//! ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `kit`.

mod answer_rows;
mod code;
mod edge_rows;
mod fixture;
mod suite;

pub use answer_rows::{CELL_ECHO, FRESH, IN_WINDOW, NAMED, UNITS};
pub use code::KitCode;
pub use edge_rows::{BEYOND_HORIZON, DETERMINISTIC, OUTSIDE_COVERAGE};
pub use fixture::Fixture;
pub use fs_kernel_types_conformance::{Need, Options, Report, RuleId, run};
pub use suite::WeatherSourceSuite;
