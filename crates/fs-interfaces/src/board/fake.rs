//! `FakeCards`, `FakeColumns`: in-memory sources for the tests of the board and of the conformance kits.
//!
//! Pattern: Fake (test double) behind the Strategy traits [`CardSource`] and [`ColumnSource`]. Deviation from a real source:
//! one field (`progress`) can pick the column, the filter is not read, the cursor is the index of the next card. Test equipment:
//! only with the cargo feature `conformance`.

use super::{Card, CardAsk, CardPage, CardSource, Column, ColumnAsk, ColumnSource, Source};
use crate::module::{Refusal, Value};
use crate::object::{Keyed, ObjectRef, Reply};
use fs_kernel_types::Reference;

/// How many cards a page holds when the asker names no limit.
const DEFAULT_PAGE: usize = 50;

/// One card of the fake: who may see it (empty = everybody), its value and its title.
#[derive(Clone, Debug)]
pub struct Row {
    /// Kind and identity.
    pub object: ObjectRef,
    /// The value that picks the column.
    pub value: String,
    /// A field that is given only when asked for.
    pub title: String,
    /// Who sees it; empty = everybody.
    pub seen_by: Vec<Reference>,
}

/// The cards of ONE kind.
#[derive(Clone, Debug)]
pub struct FakeCards {
    key: String,
    rows: Vec<Row>,
}

impl FakeCards {
    /// A source of the kind `key` with these rows.
    #[must_use]
    pub fn new(key: &str, rows: Vec<Row>) -> Self {
        Self {
            key: key.into(),
            rows,
        }
    }
}

impl Keyed for FakeCards {
    fn key(&self) -> &str {
        &self.key
    }
}

impl CardSource for FakeCards {
    fn serves(&self, source: &Source) -> Result<(), Refusal> {
        if source.kind == self.key && source.by == "progress" {
            Ok(())
        } else {
            Err(Refusal::forbidden("unknown-by"))
        }
    }

    fn cards<'a>(&'a self, ask: CardAsk<'a>) -> Reply<'a, CardPage> {
        Box::pin(async move {
            self.serves(ask.source)?;
            let seen: Vec<&Row> = self
                .rows
                .iter()
                .filter(|r| r.seen_by.is_empty() || r.seen_by.contains(&ask.who.person().id))
                .collect();
            let from = ask.cursor.parse::<usize>().unwrap_or(0);
            let size = match usize::try_from(ask.limit).unwrap_or(usize::MAX) {
                0 => DEFAULT_PAGE,
                n => n,
            };
            let page: Vec<Card> = seen
                .iter()
                .skip(from)
                .take(size)
                .map(|r| {
                    let mut c = Card::new(r.object.clone(), &r.value);
                    if ask.asked.shows("title") {
                        c.values.push(Value::new("title", &r.title));
                    }
                    c
                })
                .collect();
            let end = from + page.len();
            let next = if end < seen.len() {
                end.to_string()
            } else {
                String::new()
            };
            Ok(CardPage::new(page, &next))
        })
    }
}

/// The board's own columns, as stored (the source `list`).
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeColumns;

impl Keyed for FakeColumns {
    fn key(&self) -> &'static str {
        "list"
    }
}

impl ColumnSource for FakeColumns {
    fn columns<'a>(&'a self, ask: ColumnAsk<'a>) -> Reply<'a, Vec<Column>> {
        Box::pin(async move { Ok(ask.stored.to_vec()) })
    }

    fn column_of<'a>(&self, columns: &'a [Column], value: &str) -> Option<&'a Column> {
        columns.iter().find(|c| c.values.iter().any(|v| v == value))
    }
}
