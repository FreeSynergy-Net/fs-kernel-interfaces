//! What a source under test offers to the kits.
//!
//! Pattern: Abstract Factory (the source plus the world the rules ask it about) + Parameter Object (the world).

use crate::board::{CardSource, Column, ColumnSource, Source};
use crate::module::Context;
use crate::object::ObjectRef;

/// What exists for a card source, as the fixture knows it.
#[derive(Clone, Debug)]
pub struct CardWorld {
    /// A source the card source serves; its kind is the key of the card source.
    pub source: Source,
    /// The asker of every call.
    pub who: Context,
    /// What `who` sees under `source`, in the order of the owner module, with the value that picks the column.
    pub visible: Vec<(ObjectRef, String)>,
    /// Objects of the kind that exist but that `who` may not see.
    pub hidden: Vec<ObjectRef>,
    /// A source the card source refuses (an unknown `by`).
    pub refused: Source,
}

/// Pattern: Abstract Factory - the card source under test and its world. At least two visible objects (the paging rules need them).
pub trait CardFixture {
    /// The source under test.
    fn source(&self) -> &dyn CardSource;

    /// What exists for it.
    fn world(&self) -> CardWorld;
}

/// What exists for a column source, as the fixture knows it.
#[derive(Clone, Debug)]
pub struct ColumnWorld {
    /// The asker of every call.
    pub who: Context,
    /// The objects of the board.
    pub sources: Vec<Source>,
    /// The columns the board stores.
    pub stored: Vec<Column>,
    /// What the source answers for `sources` and `stored`, left to right. At least one column that lists a value.
    pub expected: Vec<Column>,
}

/// Pattern: Abstract Factory - the column source under test and its world.
pub trait ColumnFixture {
    /// The source under test.
    fn source(&self) -> &dyn ColumnSource;

    /// What exists for it.
    fn world(&self) -> ColumnWorld;
}
