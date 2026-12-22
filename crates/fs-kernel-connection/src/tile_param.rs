//! A map tile as a parameter of a source.
//!
//! Pattern: Value Object - zoom, x and y, checked against each other.

use fs_kernel_types::TypeProblem;

/// The deepest zoom a tile may have.
pub const ZOOM_MAX: u8 = 22;

/// Pattern: Value Object - a tile of the web-mercator pyramid: `zoom` 0 to [`ZOOM_MAX`], `x` and `y` below `2^zoom`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileParam {
    zoom: u8,
    x: u32,
    y: u32,
}

impl TileParam {
    /// The tile `zoom`/`x`/`y`.
    ///
    /// # Errors
    /// [`TypeProblem::Character`] when the zoom is too deep or x or y lies outside the pyramid at that zoom.
    pub fn new(zoom: u8, x: u32, y: u32) -> Result<Self, TypeProblem> {
        if zoom > ZOOM_MAX {
            return Err(TypeProblem::Character);
        }
        let side = 1_u32 << zoom;
        if x >= side || y >= side {
            return Err(TypeProblem::Character);
        }
        Ok(Self { zoom, x, y })
    }

    /// The text that names this tile in a cache key.
    pub(crate) fn key(self) -> String {
        format!("tile:{}/{}/{}", self.zoom, self.x, self.y)
    }
}
