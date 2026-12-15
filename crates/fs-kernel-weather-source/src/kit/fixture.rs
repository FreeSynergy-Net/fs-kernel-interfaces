//! What an implementor hands the kit.
//!
//! Pattern: Strategy - each implementor supplies its source and the asks to test it with; the rows know no provider.

use crate::{Cell, TimeWindow, WeatherSource};

/// Pattern: Strategy - the source under test and the asks the rows make.
pub trait Fixture {
    /// The source under test.
    fn source(&self) -> &dyn WeatherSource;

    /// A cell the source covers.
    fn covered_cell(&self) -> &Cell;

    /// A window the source answers for (it must hold at least one sample).
    fn answered_window(&self) -> &TimeWindow;

    /// A cell the source does NOT cover, if it has an edge to test; `None` leaves the row to a partial run.
    fn uncovered_cell(&self) -> Option<&Cell>;

    /// A window that starts beyond the source's horizon, if it has one; `None` leaves the row to a partial run.
    fn window_beyond_horizon(&self) -> Option<&TimeWindow>;
}
