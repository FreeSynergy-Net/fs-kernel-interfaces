//! Mutants of the fakes: a source with ONE rule broken must make its kit red.
//!
//! Pattern: Decorator (a source around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the kits stop noticing a broken rule.
mod board_common;

use board_common::{CardsFx, ColumnsFx, now, obj, rows};
use fs_kernel_interfaces::board::conformance::{run_cards, run_columns};
use fs_kernel_interfaces::board::fake::{FakeCards, FakeColumns};
use fs_kernel_interfaces::board::{
    Card, CardAsk, CardPage, CardSource, Column, ColumnAsk, ColumnSource, Source,
};
use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::{Keyed, Reply};
use std::cell::Cell;

#[derive(Clone, Copy, Debug)]
enum CardFault {
    None,
    WrongKey,
    ServesAll,
    CardsIgnoreServes,
    ShowHidden,
    BigPages,
    NoCursor,
    SameCursor,
    ValuesLeak,
    NoValue,
    Reversed,
}

struct Cards {
    inner: FakeCards,
    fault: CardFault,
}

impl Keyed for Cards {
    fn key(&self) -> &str {
        if matches!(self.fault, CardFault::WrongKey) {
            "Other"
        } else {
            self.inner.key()
        }
    }
}

impl CardSource for Cards {
    fn serves(&self, source: &Source) -> Result<(), Refusal> {
        if matches!(self.fault, CardFault::ServesAll) {
            return Ok(());
        }
        self.inner.serves(source)
    }

    fn cards<'a>(&'a self, ask: CardAsk<'a>) -> Reply<'a, CardPage> {
        Box::pin(async move {
            let source = ask.source;
            let fault = self.fault;
            let ask = if matches!(fault, CardFault::BigPages) {
                {
                    let cursor = ask.cursor;
                    ask.page(cursor, 100)
                }
            } else {
                ask
            };
            let given = if matches!(fault, CardFault::ValuesLeak) {
                ask.asking(fs_kernel_interfaces::object::Disclosure::everything())
            } else {
                ask
            };
            let cursor = given.cursor.to_owned();
            let mut page = match self.inner.cards(given).await {
                Err(_) if matches!(fault, CardFault::CardsIgnoreServes) => {
                    return Ok(CardPage::default());
                }
                other => other?,
            };
            match fault {
                CardFault::ShowHidden if page.cards.len() < 5 && source.kind == "Task" => {
                    page.cards.push(Card::new(obj("h1"), "open"));
                }
                CardFault::NoCursor => page.next.clear(),
                CardFault::SameCursor if !page.next.is_empty() => page.next = cursor,
                CardFault::NoValue => page.cards.iter_mut().for_each(|c| c.value.clear()),
                CardFault::Reversed => page.cards.reverse(),
                CardFault::ValuesLeak => page
                    .cards
                    .iter_mut()
                    .for_each(|c| c.values.push(Value::new("title", "leak"))),
                _ => {}
            }
            Ok(page)
        })
    }
}

const CARD_MUTANTS: [(CardFault, &str); 10] = [
    (CardFault::WrongKey, "key: the key is the kind"),
    (CardFault::ServesAll, "serves: an unknown field"),
    (
        CardFault::CardsIgnoreServes,
        "cards: a source that is not served",
    ),
    (
        CardFault::ShowHidden,
        "cards: an object the asker may not see",
    ),
    (CardFault::BigPages, "cards: pages of one card"),
    (CardFault::NoCursor, "cards: pages of one card"),
    (CardFault::SameCursor, "cards: pages of one card"),
    (
        CardFault::ValuesLeak,
        "cards: nothing is given of the fields",
    ),
    (CardFault::NoValue, "cards: every visible object once"),
    (CardFault::Reversed, "cards: every visible object once"),
];

#[test]
fn the_card_wrapper_without_a_fault_passes() {
    let fx = CardsFx::new(Cards {
        inner: FakeCards::new("Task", rows()),
        fault: CardFault::None,
    });
    let r = now(run_cards(&fx));
    assert!(r.is_complete(), "{:#?}", r.failures());
}

#[test]
fn every_card_mutant_is_noticed_by_its_rule() {
    for (fault, rule) in CARD_MUTANTS {
        let fx = CardsFx::new(Cards {
            inner: FakeCards::new("Task", rows()),
            fault,
        });
        let report = now(run_cards(&fx));
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum ColumnFault {
    None,
    DropLast,
    Unstable,
    DuplicateIds,
    RightMost,
    UnknownToFirst,
    Invented,
    EmptyToFirst,
}

struct Columns {
    inner: FakeColumns,
    fault: ColumnFault,
    calls: Cell<u32>,
}

impl Keyed for Columns {
    fn key(&self) -> &'static str {
        "list"
    }
}

impl ColumnSource for Columns {
    fn columns<'a>(&'a self, ask: ColumnAsk<'a>) -> Reply<'a, Vec<Column>> {
        Box::pin(async move {
            self.calls.set(self.calls.get() + 1);
            let mut c = self.inner.columns(ask).await?;
            match self.fault {
                ColumnFault::DropLast => {
                    c.pop();
                }
                ColumnFault::Unstable if self.calls.get().is_multiple_of(2) => c.reverse(),
                ColumnFault::DuplicateIds => c.iter_mut().for_each(|x| x.id = "same".into()),
                _ => {}
            }
            Ok(c)
        })
    }

    fn column_of<'a>(&self, columns: &'a [Column], value: &str) -> Option<&'a Column> {
        match self.fault {
            ColumnFault::RightMost => columns
                .iter()
                .rev()
                .find(|c| c.values.iter().any(|v| v == value)),
            ColumnFault::UnknownToFirst => self
                .inner
                .column_of(columns, value)
                .or_else(|| columns.first()),
            ColumnFault::Invented => self
                .inner
                .column_of(columns, value)
                .or_else(|| Some(Box::leak(Box::new(Column::new("zzconf-ghost", "Ghost"))))),
            ColumnFault::EmptyToFirst if columns.is_empty() => None,
            _ => self.inner.column_of(columns, value),
        }
    }
}

const COLUMN_MUTANTS: [(ColumnFault, &str); 6] = [
    (ColumnFault::DropLast, "columns: the columns of the board"),
    (ColumnFault::Unstable, "columns: asking again"),
    (
        ColumnFault::DuplicateIds,
        "columns: every column has an identity",
    ),
    (
        ColumnFault::RightMost,
        "column_of: a value two columns list",
    ),
    (
        ColumnFault::UnknownToFirst,
        "column_of: a value no column lists",
    ),
    (ColumnFault::Invented, "column_of: a value no column lists"),
];

fn columns(fault: ColumnFault) -> ColumnsFx<Columns> {
    ColumnsFx::new(Columns {
        inner: FakeColumns,
        fault,
        calls: Cell::new(0),
    })
}

#[test]
fn the_column_wrapper_without_a_fault_passes() {
    let r = now(run_columns(&columns(ColumnFault::None)));
    assert!(r.is_complete(), "{:#?}", r.failures());
    let r = now(run_columns(&columns(ColumnFault::EmptyToFirst)));
    assert!(r.is_complete(), "{:#?}", r.failures());
}

#[test]
fn every_column_mutant_is_noticed_by_its_rule() {
    for (fault, rule) in COLUMN_MUTANTS {
        let report = now(run_columns(&columns(fault)));
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}
