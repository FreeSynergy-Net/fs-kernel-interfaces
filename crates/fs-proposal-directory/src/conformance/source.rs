//! The reading rows of `ProposalSource`, the fixture and the suite.
//!
//! Pattern: Strategy - each implementor supplies its provider and its samples behind [`SourceFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use super::source_write::{
    delete_draft, foreign_forbidden, new_draft, stale_revision, stale_state, unsupported,
};
use crate::proposals_v1::{
    CAPABILITIES, Error, Page, Proposal, ProposalDraft, ProposalQuery, ProposalSource, Purpose,
    Reference,
};

/// The samples of a run. Everything is seen by the asking person of the provider under test.
#[derive(Clone, Debug)]
pub struct SourceCase {
    /// A proposal the person may read. The limit row needs a second readable one in the provider.
    pub readable: Reference,
    /// A proposal that exists and the person may NOT read.
    pub hidden: Reference,
    /// A reference no proposal has.
    pub absent: Reference,
    /// A draft the person may create.
    pub draft: ProposalDraft,
    /// A draft in the name of somebody the person may not act for.
    pub foreign: ProposalDraft,
}

/// Pattern: Strategy - one implementor of [`ProposalSource`], as the kit sees it.
pub trait SourceFixture {
    /// The provider, acting for one person.
    fn source(&self) -> &dyn ProposalSource;
    /// The samples.
    fn case(&self) -> &SourceCase;
}

pub mod rows {
    //! The ids of the rows of [`SourceSuite`](super::SourceSuite).
    use fs_conformance::RuleId;
    /// Every capability name of the contract is answered, on or off.
    pub const NAMED: RuleId = RuleId::new("proposals.capabilities-named");
    /// What may be read is read.
    pub const READS: RuleId = RuleId::new("proposals.reads");
    /// What may not be read is not found, like what does not exist.
    pub const HIDDEN: RuleId = RuleId::new("proposals.hidden-is-not-found");
    /// A search never lists what may not be read.
    pub const SEARCH_HIDES: RuleId = RuleId::new("proposals.search-hides");
    /// A set field of the query narrows.
    pub const NARROWS: RuleId = RuleId::new("proposals.search-narrows");
    /// A page holds at most `limit`.
    pub const LIMIT: RuleId = RuleId::new("proposals.search-limit");
    /// A capability that is off answers `Unsupported`.
    pub const UNSUPPORTED: RuleId = RuleId::new("proposals.off-is-unsupported");
    /// A created proposal is a draft that can be read.
    pub const NEW_DRAFT: RuleId = RuleId::new("proposals.new-is-draft");
    /// Nobody creates in a name they may not act for.
    pub const FOREIGN: RuleId = RuleId::new("proposals.foreign-is-forbidden");
    /// An edit against an old revision changes nothing.
    pub const STALE: RuleId = RuleId::new("proposals.stale-edit");
    /// A state change against an old revision changes nothing.
    pub const STALE_STATE: RuleId = RuleId::new("proposals.stale-state");
    /// A draft is deleted against its current revision only.
    pub const DELETE: RuleId = RuleId::new("proposals.delete-draft");
}
use rows::{
    DELETE, FOREIGN, HIDDEN, LIMIT, NAMED, NARROWS, NEW_DRAFT, READS, SEARCH_HIDES, STALE,
    STALE_STATE, UNSUPPORTED,
};

pub(super) fn offers(f: &dyn SourceFixture, capability: &str) -> bool {
    f.source()
        .capabilities()
        .0
        .iter()
        .any(|(name, on)| name == capability && *on)
}

const PAGES_MAX: usize = 1000;

/// Every proposal a query lists, page by page.
async fn all(
    f: &dyn SourceFixture,
    query: &ProposalQuery,
    limit: u32,
) -> Result<Vec<Proposal>, Not> {
    let mut from = None;
    let mut out = Vec::new();
    for _ in 0..PAGES_MAX {
        let Page { items, next } = f
            .source()
            .search(query, from, limit)
            .await
            .map_err(|_| Not::Broke("search failed"))?;
        hold(items.len() <= limit as usize, "a page over the limit")?;
        out.extend(items);
        match next {
            Some(n) => from = Some(n),
            None => return Ok(out),
        }
    }
    Err(Not::Broke("the pages never end"))
}

async fn named<F: SourceFixture>(f: &F) -> Checked {
    let caps = f.source().capabilities();
    hold(
        CAPABILITIES
            .iter()
            .all(|c| caps.0.iter().any(|(name, _)| name == c)),
        "a capability name is not answered",
    )
}

async fn reads<F: SourceFixture>(f: &F) -> Checked {
    let got = f.source().get(&f.case().readable).await;
    hold(
        got.is_ok_and(|p| p.id == f.case().readable),
        "get does not give the readable proposal",
    )
}

async fn hidden<F: SourceFixture>(f: &F) -> Checked {
    for id in [&f.case().hidden, &f.case().absent] {
        hold(
            matches!(f.source().get(id).await, Err(Error::NotFound)),
            "hidden or absent is not NotFound",
        )?;
    }
    Ok(())
}

async fn search_hides<F: SourceFixture>(f: &F) -> Checked {
    let listed = all(f, &ProposalQuery::default(), 50).await?;
    hold(
        listed.iter().any(|p| p.id == f.case().readable),
        "the readable proposal is not listed",
    )?;
    hold(
        listed.iter().all(|p| p.id != f.case().hidden),
        "a hidden proposal is listed",
    )
}

async fn narrows<F: SourceFixture>(f: &F) -> Checked {
    for purpose in [Purpose::Offer, Purpose::Request] {
        let query = ProposalQuery {
            purpose: Some(purpose),
            ..ProposalQuery::default()
        };
        let listed = all(f, &query, 50).await?;
        hold(
            listed.iter().all(|p| p.purpose == purpose),
            "the purpose of the query does not narrow",
        )?;
    }
    Ok(())
}

async fn limit<F: SourceFixture>(f: &F) -> Checked {
    if all(f, &ProposalQuery::default(), 50).await?.len() < 2 {
        return Err(Not::Missing(Need::new("proposals.two-readable")));
    }
    all(f, &ProposalQuery::default(), 1).await.map(|_| ())
}

row!(Named, SourceFixture, NAMED, named);
row!(Reads, SourceFixture, READS, reads);
row!(Hidden, SourceFixture, HIDDEN, hidden);
row!(SearchHides, SourceFixture, SEARCH_HIDES, search_hides);
row!(Narrows, SourceFixture, NARROWS, narrows);
row!(Limit, SourceFixture, LIMIT, limit);
row!(Unsupported, SourceFixture, UNSUPPORTED, unsupported);
row!(NewDraft, SourceFixture, NEW_DRAFT, new_draft);
row!(Foreign, SourceFixture, FOREIGN, foreign_forbidden);
row!(StaleRevision, SourceFixture, STALE, stale_revision);
row!(StaleState, SourceFixture, STALE_STATE, stale_state);
row!(Delete, SourceFixture, DELETE, delete_draft);

/// The rows of [`rows`], for every provider. A read-only provider runs partial (or skips the writing rows by name).
#[derive(Clone, Copy, Debug)]
pub struct SourceSuite;

impl<F: SourceFixture> Suite<F> for SourceSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("proposal-source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Named),
            Box::new(Reads),
            Box::new(Hidden),
            Box::new(SearchHides),
            Box::new(Narrows),
            Box::new(Limit),
            Box::new(Unsupported),
            Box::new(NewDraft),
            Box::new(Foreign),
            Box::new(StaleRevision),
            Box::new(StaleState),
            Box::new(Delete),
        ]
    }
}
