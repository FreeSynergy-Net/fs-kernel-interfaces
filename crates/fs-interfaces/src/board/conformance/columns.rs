//! The rows of `ColumnSource`, the fixture and the suite.
//!
//! Pattern: Strategy - each implementor supplies its source and its samples behind [`ColumnFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use crate::board::{Column, ColumnAsk, ColumnSource, Source};
use crate::module::Context;

/// The key of the source that answers the stored columns of the board.
const STORED_LIST: &str = "list";

/// The samples of a run.
#[derive(Clone, Debug)]
pub struct ColumnCase {
    /// The asker.
    pub who: Context,
    /// The objects of the board.
    pub sources: Vec<Source>,
    /// The columns the board stores; the answer for them lists at least one value.
    pub stored: Vec<Column>,
}

/// Pattern: Strategy - one implementor of [`ColumnSource`], as the kit sees it.
pub trait ColumnFixture {
    /// The source.
    fn source(&self) -> &dyn ColumnSource;
    /// The samples.
    fn case(&self) -> &ColumnCase;
}

pub mod rows {
    //! The ids of the rows of [`ColumnSuite`](super::ColumnSuite).
    use fs_conformance::RuleId;
    /// Every column has an identity of its own.
    pub const IDS: RuleId = RuleId::new("columns.ids");
    /// The same ask gives the same columns.
    pub const STABLE: RuleId = RuleId::new("columns.stable");
    /// A value a column lists stands in a column of the answer that lists it.
    pub const PLACES: RuleId = RuleId::new("columns.places");
    /// A value no column lists stands in none.
    pub const UNLISTED: RuleId = RuleId::new("columns.unlisted-nowhere");
    /// The source `list` answers the stored columns.
    pub const STORED: RuleId = RuleId::new("columns.list-is-stored");
}
use rows::{IDS, PLACES, STABLE, STORED, UNLISTED};

async fn columns(f: &dyn ColumnFixture) -> Result<Vec<Column>, Not> {
    let case = f.case();
    f.source()
        .columns(ColumnAsk::new(&case.who, &case.sources, &case.stored))
        .await
        .map_err(|_| Not::Broke("columns refused"))
}

async fn ids<F: ColumnFixture>(f: &F) -> Checked {
    let all = columns(f).await?;
    hold(!all.is_empty(), "no column at all")?;
    let own = all
        .iter()
        .enumerate()
        .all(|(at, c)| !c.id.is_empty() && all[..at].iter().all(|o| o.id != c.id));
    hold(own, "a column without an identity of its own")
}

async fn stable<F: ColumnFixture>(f: &F) -> Checked {
    hold(
        columns(f).await? == columns(f).await?,
        "the same ask gives other columns",
    )
}

async fn places<F: ColumnFixture>(f: &F) -> Checked {
    let all = columns(f).await?;
    if all.iter().all(|c| c.values.is_empty()) {
        return Err(Not::Missing(Need::new("columns.values")));
    }
    for value in all.iter().flat_map(|c| &c.values) {
        let found = f.source().column_of(&all, value);
        hold(
            found.is_some_and(|c| {
                c.values.contains(value) && all.iter().any(|own| std::ptr::eq(own, c))
            }),
            "a listed value does not stand where it is listed",
        )?;
    }
    Ok(())
}

async fn unlisted<F: ColumnFixture>(f: &F) -> Checked {
    let all = columns(f).await?;
    hold(
        f.source()
            .column_of(&all, "no-such-value-of-the-kit")
            .is_none(),
        "a value no column lists stands somewhere",
    )
}

async fn stored<F: ColumnFixture>(f: &F) -> Checked {
    if f.source().key() != STORED_LIST {
        return Err(Not::OtherSort(Need::new("columns.source-list")));
    }
    hold(
        columns(f).await? == f.case().stored,
        "the stored columns are not the answer",
    )
}

row!(Ids, ColumnFixture, IDS, ids);
row!(Stable, ColumnFixture, STABLE, stable);
row!(Places, ColumnFixture, PLACES, places);
row!(Unlisted, ColumnFixture, UNLISTED, unlisted);
row!(Stored, ColumnFixture, STORED, stored);

/// The rows of [`rows`], for every column source.
#[derive(Clone, Copy, Debug)]
pub struct ColumnSuite;

impl<F: ColumnFixture> Suite<F> for ColumnSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("column-source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Ids),
            Box::new(Stable),
            Box::new(Places),
            Box::new(Unlisted),
            Box::new(Stored),
        ]
    }
}
