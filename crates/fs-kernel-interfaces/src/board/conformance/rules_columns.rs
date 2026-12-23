//! The rules of `ColumnSource`: the key, the answer, the order, `column_of`.
//!
//! Pattern: Template method (the rules of one port, each one a few checks through the trait).

use super::fixture::ColumnFixture;
use crate::board::{Column, ColumnAsk};
use fs_kernel_fixture_kit::Report;

/// Run ALL rules of `ColumnSource` against the source of the fixture.
pub async fn run_columns(fixture: &dyn ColumnFixture) -> Report {
    let (s, world) = (fixture.source(), fixture.world());
    let mut r = Report::default();
    r.ensure(!s.key().is_empty(), "key: the source has a name");
    let ask = || ColumnAsk::new(&world.who, &world.sources, &world.stored);
    let answer = s.columns(ask()).await;
    r.ensure(
        answer.as_ref().ok() == Some(&world.expected),
        "columns: the columns of the board, left to right, with their limits and values",
    );
    r.ensure(
        s.columns(ask()).await.ok() == answer.as_ref().ok().cloned(),
        "columns: asking again gives the same columns",
    );
    let cols = answer.unwrap_or_default();
    let mut ids: Vec<&str> = cols.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    r.ensure(
        ids.len() == cols.len() && cols.iter().all(|c| !c.id.is_empty()),
        "columns: every column has an identity of its own",
    );
    r.ensure(
        cols.iter().any(|c| !c.values.is_empty()),
        "world: the fixture holds a column that lists a value",
    );
    for (n, c) in cols.iter().enumerate() {
        for v in &c.values {
            let want = cols.iter().position(|x| x.values.contains(v));
            let got = s
                .column_of(&cols, v)
                .and_then(|g| cols.iter().position(|x| std::ptr::eq(x, g)));
            r.ensure(
                got == want && want.is_some_and(|w| w <= n),
                "column_of: a listed value is in the left-most column that lists it, taken from the given columns",
            );
        }
    }
    r.ensure(
        s.column_of(&cols, "zzconf-no-column-lists-this").is_none(),
        "column_of: a value no column lists is in none",
    );
    r.ensure(
        s.column_of(&[], "zzconf-x").is_none(),
        "column_of: without columns it is in none",
    );
    let mut both = [Column::new("zzconf-a", "A"), Column::new("zzconf-b", "B")];
    for c in &mut both {
        c.values.push("zzconf-v".into());
    }
    r.ensure(
        s.column_of(&both, "zzconf-v")
            .is_some_and(|c| c.id == "zzconf-a"),
        "column_of: a value two columns list is in the left one",
    );
    r.ensure(
        s.column_of(&both[1..], "zzconf-v")
            .is_some_and(|c| c.id == "zzconf-b"),
        "column_of: only the given columns count",
    );
    r
}
