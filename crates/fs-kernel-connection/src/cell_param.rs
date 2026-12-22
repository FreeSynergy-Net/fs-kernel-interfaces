//! A coarse cell as a parameter of a source.
//!
//! Pattern: Value Object - a position coarsened to hundredths of a degree, never an exact point.

use fs_kernel_types::TypeProblem;

/// Pattern: Value Object - a cell on the 0.01 degree grid (the finest a source may hear, as in the weather standard): latitude and
/// longitude in whole hundredths of a degree, inside the globe. No finer position can be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellParam {
    lat: i32,
    lon: i32,
}

impl CellParam {
    /// The cell at `lat` and `lon`, both in hundredths of a degree (`5250`, `720` is 52.50 N, 7.20 E).
    ///
    /// # Errors
    /// [`TypeProblem::Character`] when the cell lies outside latitude +-90 or longitude +-180.
    pub fn from_hundredths(lat: i32, lon: i32) -> Result<Self, TypeProblem> {
        if lat.abs() > 9_000 || lon.abs() > 18_000 {
            return Err(TypeProblem::Character);
        }
        Ok(Self { lat, lon })
    }

    /// The text that names this cell in a cache key.
    pub(crate) fn key(self) -> String {
        format!("cell:{},{}", self.lat, self.lon)
    }
}
