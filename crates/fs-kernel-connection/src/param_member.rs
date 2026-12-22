//! One typed member of the parameters of a fetch.
//!
//! Pattern: Value Object - a closed set of typed members; a new kind of parameter is a new member here.

use crate::{ByteRange, CellParam, DateWindow, TileParam};

/// Pattern: Value Object - one typed, coarsened parameter. Never a free string the caller fills: the endpoint template of the
/// entry takes only these. A new member is added here when a source needs it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamMember {
    /// A coarse cell.
    Cell(CellParam),
    /// A map tile.
    Tile(TileParam),
    /// A window of dates.
    Dates(DateWindow),
    /// A range of bytes of the answer (becomes the HTTP `Range` of the request).
    Range(ByteRange),
}

impl ParamMember {
    /// The kind word and the value, as one cache-key part.
    pub(crate) fn key(self) -> String {
        match self {
            Self::Cell(c) => c.key(),
            Self::Tile(t) => t.key(),
            Self::Dates(d) => d.key(),
            Self::Range(r) => r.key(),
        }
    }

    /// The kind word alone: two members of one kind are refused.
    pub(crate) fn kind(self) -> &'static str {
        match self {
            Self::Cell(_) => "cell",
            Self::Tile(_) => "tile",
            Self::Dates(_) => "dates",
            Self::Range(_) => "range",
        }
    }
}
