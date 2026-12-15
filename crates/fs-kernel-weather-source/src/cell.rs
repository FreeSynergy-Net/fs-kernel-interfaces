//! A coarsened position: the only place a weather source ever hears of.
//!
//! Pattern: Value Object - a position reduced to the cell of a grid, so a person's exact place never leaves the machine.

use std::fmt;

use fs_kernel_types::{GeoPoint, TypeProblem};

use crate::Grid;

/// Pattern: Value Object - one cell of a [`Grid`]: no name, no person, no height, no uncertainty; only which square of the
/// earth. Built from a point by [`Cell::of`], which is the one place the coarsening happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    grid: Grid,
    south: i32,
    west: i32,
}

/// The index of the cell that holds `degrees` (floor, so a cell is `[start, start + grid)`).
#[allow(clippy::cast_possible_truncation)] // degrees are -180..180, so hundredths / grid is far inside i32
fn index(degrees: f64, grid: Grid) -> i32 {
    let hundredths = (degrees * 100.0).floor() as i64;
    hundredths.div_euclid(i64::from(grid.hundredths())) as i32
}

impl Cell {
    /// The cell of `grid` that holds `point`; everything else about the point is dropped.
    #[must_use]
    pub fn of(point: &GeoPoint, grid: Grid) -> Self {
        Self {
            grid,
            south: index(point.lat(), grid),
            west: index(point.lon(), grid),
        }
    }

    /// The grid this cell belongs to.
    #[must_use]
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// The middle of the cell, kept inside the valid range of latitude and longitude.
    ///
    /// # Errors
    /// The problem of [`GeoPoint::from_lat_lon`] (cannot happen for a cell made by [`Cell::of`]).
    pub fn centre(&self) -> Result<GeoPoint, TypeProblem> {
        let g = f64::from(self.grid.hundredths());
        let middle = |cell: i32| (f64::from(cell) * g + g / 2.0) / 100.0;
        GeoPoint::from_lat_lon(
            middle(self.south).clamp(-90.0, 90.0),
            middle(self.west).clamp(-180.0, 179.99),
        )
    }
}

impl fmt::Display for Cell {
    /// `grid/lat/lon` in cell units, a stable cache key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}/{}", self.grid.hundredths(), self.south, self.west)
    }
}
