//! The area a fake source covers.
//!
//! Pattern: Value Object - a box of two corners.

use fs_kernel_types::GeoPoint;

use crate::Cell;

/// Pattern: Value Object - the covered box, south-west to north-east; a cell is covered when its middle is inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    south_west: GeoPoint,
    north_east: GeoPoint,
}

impl Area {
    /// The box between two corners.
    #[must_use]
    pub fn between(south_west: GeoPoint, north_east: GeoPoint) -> Self {
        Self {
            south_west,
            north_east,
        }
    }

    /// Whether the middle of `cell` lies in the box.
    #[must_use]
    pub fn covers(&self, cell: &Cell) -> bool {
        cell.centre().is_ok_and(|middle| {
            (self.south_west.lat()..=self.north_east.lat()).contains(&middle.lat())
                && (self.south_west.lon()..=self.north_east.lon()).contains(&middle.lon())
        })
    }
}
