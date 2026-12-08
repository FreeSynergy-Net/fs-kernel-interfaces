//! The writing rows of `ProposalSource`: unsupported, create, compare-and-set, delete.
//!
//! Pattern: Strategy - one check per row.

use fs_conformance::Need;

use super::SourceFixture;
use super::row::{Checked, Not, hold};
use super::source::offers;
use crate::proposals_v1::{
    BasicValue, Clash, Error, Proposal, ProposalPatch, ProposalState, Result, Text,
    UnsupportedReason,
};

const WRITE: &str = "proposal.write";
const STATE: &str = "proposal.state";

fn needs(f: &dyn SourceFixture, capability: &'static str, need: &'static str) -> Checked {
    if offers(f, capability) {
        Ok(())
    } else {
        Err(Not::Missing(Need::new(need)))
    }
}

fn unsupported_answer<T>(answer: &Result<T>) -> Checked {
    hold(
        matches!(
            answer,
            Err(Error::Unsupported {
                reason: UnsupportedReason::NoCapability,
                ..
            })
        ),
        "a capability that is off does not answer Unsupported",
    )
}

pub(super) async fn unsupported<F: SourceFixture>(f: &F) -> Checked {
    let known = f
        .source()
        .get(&f.case().readable)
        .await
        .map_err(|_| Not::Broke("get failed"))?;
    let (id, revision) = (&known.id, known.revision);
    if !offers(f, WRITE) {
        unsupported_answer(&f.source().create(f.case().draft.clone()).await)?;
        unsupported_answer(
            &f.source()
                .edit(id, revision, ProposalPatch::default())
                .await,
        )?;
        unsupported_answer(&f.source().delete_draft(id, revision).await)?;
    }
    if !offers(f, STATE) {
        unsupported_answer(
            &f.source()
                .set_state(id, revision, ProposalState::Paused)
                .await,
        )?;
    }
    Ok(())
}

async fn created(f: &dyn SourceFixture) -> std::result::Result<Proposal, Not> {
    needs(f, WRITE, WRITE)?;
    f.source()
        .create(f.case().draft.clone())
        .await
        .map_err(|_| Not::Broke("create failed"))
}

fn renamed(name: &str) -> std::result::Result<ProposalPatch, Not> {
    Ok(ProposalPatch {
        name: Some(Text::parse(name).map_err(|_| Not::Broke("name"))?),
        ..ProposalPatch::default()
    })
}

/// A new draft and the same one after one edit: the first revision is then old.
async fn edited(f: &dyn SourceFixture) -> std::result::Result<(Proposal, Proposal), Not> {
    let old = created(f).await?;
    let new = f
        .source()
        .edit(&old.id, old.revision, renamed("first")?)
        .await
        .map_err(|_| Not::Broke("edit failed"))?;
    hold(new.revision != old.revision, "an edit keeps the revision")?;
    Ok((old, new))
}

fn stale<T>(answer: &Result<T>) -> Checked {
    hold(
        matches!(answer, Err(Error::Conflict(Clash::StaleRevision))),
        "an old revision is not StaleRevision",
    )
}

async fn unchanged(f: &dyn SourceFixture, as_it_was: &Proposal) -> Checked {
    let now = f.source().get(&as_it_was.id).await;
    hold(
        now.is_ok_and(|p| p == *as_it_was),
        "a refused write changed the proposal",
    )
}

pub(super) async fn new_draft<F: SourceFixture>(f: &F) -> Checked {
    let new = created(f).await?;
    hold(new.state == ProposalState::Draft, "a new one is no draft")?;
    let draft = &f.case().draft;
    hold(
        new.name == draft.name && new.attributed_to == draft.attributed_to,
        "the draft is not what was handed in",
    )?;
    unchanged(f, &new).await
}

pub(super) async fn foreign_forbidden<F: SourceFixture>(f: &F) -> Checked {
    needs(f, WRITE, WRITE)?;
    let answer = f.source().create(f.case().foreign.clone()).await;
    hold(
        matches!(answer, Err(Error::Forbidden { .. })),
        "created in a foreign name",
    )
}

pub(super) async fn stale_revision<F: SourceFixture>(f: &F) -> Checked {
    let (old, new) = edited(f).await?;
    stale(
        &f.source()
            .edit(&old.id, old.revision, renamed("second")?)
            .await,
    )?;
    unchanged(f, &new).await
}

pub(super) async fn stale_state<F: SourceFixture>(f: &F) -> Checked {
    needs(f, STATE, STATE)?;
    let (old, new) = edited(f).await?;
    stale(
        &f.source()
            .set_state(&old.id, old.revision, ProposalState::Open)
            .await,
    )?;
    unchanged(f, &new).await
}

pub(super) async fn delete_draft<F: SourceFixture>(f: &F) -> Checked {
    let (old, new) = edited(f).await?;
    stale(&f.source().delete_draft(&old.id, old.revision).await)?;
    unchanged(f, &new).await?;
    hold(
        f.source().delete_draft(&new.id, new.revision).await.is_ok(),
        "the draft is not deleted",
    )?;
    hold(
        matches!(f.source().get(&new.id).await, Err(Error::NotFound)),
        "a deleted draft is still read",
    )
}
