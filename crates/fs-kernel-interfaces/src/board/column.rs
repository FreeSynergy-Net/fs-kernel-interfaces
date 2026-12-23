//! The columns of a board, which objects it shows, and the port that says where the columns come from.
//!
//! Pattern: Value Object ([`Source`], [`Column`]) + Parameter Object ([`ColumnAsk`]) + Strategy ([`ColumnSource`]).

use crate::module::Context;
use crate::object::{ConditionSpec, Keyed, Reply};

/// Pattern: Value Object - which objects are on a board, and which of their fields picks the column.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Source {
    /// One kind of object (`Task`); the key of its [`CardSource`](super::CardSource).
    pub kind: String,
    /// Which objects of the kind (`where`); `None` = every one.
    pub filter: Option<ConditionSpec>,
    /// The ONE field of the kind whose value picks the column (field name of the owner module).
    pub by: String,
}

impl Source {
    /// Every object of `kind`, its column picked by the field `by`.
    #[must_use]
    pub fn new(kind: &str, by: &str) -> Self {
        Self {
            kind: kind.into(),
            filter: None,
            by: by.into(),
        }
    }

    /// Only the objects `filter` holds for.
    #[must_use]
    pub fn filtered(mut self, filter: ConditionSpec) -> Self {
        self.filter = Some(filter);
        self
    }
}

/// Pattern: Value Object - one column.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Column {
    /// Its identity on the board.
    pub id: String,
    /// The name people see.
    pub name: String,
    /// The most cards it should hold; 0 = no limit. Reported, never enforced.
    pub limit: u32,
    /// The values of [`Source::by`] whose cards stand here unless they were placed elsewhere.
    pub values: Vec<String>,
}

impl Column {
    /// The column `id` called `name`, without limit and values.
    #[must_use]
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ..Self::default()
        }
    }
}

/// Pattern: Parameter Object - what a column source may read to name the columns of one board.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ColumnAsk<'a> {
    /// The asker, from the connection: a source that reads another module reads for this one.
    pub who: &'a Context,
    /// The objects of the board.
    pub sources: &'a [Source],
    /// The columns the board stores (the whole answer of the source `list`).
    pub stored: &'a [Column],
}

impl<'a> ColumnAsk<'a> {
    /// The columns for `who` of a board with `sources` and the `stored` columns.
    #[must_use]
    pub fn new(who: &'a Context, sources: &'a [Source], stored: &'a [Column]) -> Self {
        Self {
            who,
            sources,
            stored,
        }
    }
}

/// Pattern: Strategy (in a Registry) - where the columns of a board come from; [`Keyed::key`] names the source (`list` = the
/// board's own columns with their values).
///
/// Local on purpose (no `Send + Sync`): it answers with the local [`Reply`] in the module's `LocalSet`.
pub trait ColumnSource: Keyed {
    /// The columns, left to right.
    fn columns<'a>(&'a self, ask: ColumnAsk<'a>) -> Reply<'a, Vec<Column>>;

    /// The column of `columns` (as answered by [`ColumnSource::columns`]) in which a card with `value` stands; `None` = in none.
    /// A hand-made place on the board counts before this answer.
    fn column_of<'a>(&self, columns: &'a [Column], value: &str) -> Option<&'a Column>;
}
