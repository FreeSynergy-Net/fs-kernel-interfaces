//! The grid a point is coarsened to.
//!
//! Pattern: Value Object - the size of one cell, valid on construction, with a floor no setting may go under.

use fs_types::TypeProblem;

/// The finest grid there is, in hundredths of a degree (0.01 degree, about one kilometre). A security floor: a profile may
/// choose a coarser grid, never a finer one.
const FLOOR_HUNDREDTHS: u16 = 1;
/// The coarsest grid, in hundredths of a degree (10 degrees): beyond it a cell says nothing about the weather.
const CEILING_HUNDREDTHS: u16 = 1000;

/// Pattern: Value Object - the edge of one cell in hundredths of a degree, from the floor (0.01 degree) up to 10 degrees.
/// The grid a program actually uses is data of a settings profile; this type only refuses what is finer than the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Grid {
    hundredths: u16,
}

impl Grid {
    /// The grid of cells `hundredths` of a hundredth degree wide (10 is 0.1 degree).
    ///
    /// # Errors
    /// `OutOfRange`: finer than the floor of 0.01 degree, or coarser than 10 degrees.
    pub fn of_hundredths(hundredths: u16) -> Result<Self, TypeProblem> {
        if (FLOOR_HUNDREDTHS..=CEILING_HUNDREDTHS).contains(&hundredths) {
            Ok(Self { hundredths })
        } else {
            Err(TypeProblem::OutOfRange)
        }
    }

    /// The edge in hundredths of a degree, for the outer edge only (a setting, a key).
    #[must_use]
    pub fn hundredths(&self) -> u16 {
        self.hundredths
    }

    /// Whether this grid is at least as coarse as `other`: a profile may only move to such a grid.
    #[must_use]
    pub fn is_at_least_as_coarse_as(&self, other: &Self) -> bool {
        self.hundredths >= other.hundredths
    }
}
