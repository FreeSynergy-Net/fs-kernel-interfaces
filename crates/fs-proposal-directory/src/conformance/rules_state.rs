//! Writing: `set_state`, the ordinary road of a proposal (Draft, Open, Paused, Open).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{Audience, Clash, Error, ProposalState, Revision};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let alice = person("alice");
    let src = cx.source();
    let Some(p) = cx.created(&alice, Audience::Public, "set_state").await else {
        return;
    };
    let stale = src
        .set_state(&p.id, Revision(p.revision.0 + 40), ProposalState::Open)
        .await;
    cx.ensure(
        matches!(stale, Err(Error::Conflict(Clash::StaleRevision))),
        "set_state: a wrong base is StaleRevision",
    );
    let open = src.set_state(&p.id, p.revision, ProposalState::Open).await;
    cx.ensure(
        open.as_ref()
            .is_ok_and(|o| o.state == ProposalState::Open && o.revision > p.revision),
        "set_state: Draft to Open, the revision rises",
    );
    let Ok(open) = open else { return };
    cx.ensure(
        matches!(
            src.set_state(&p.id, open.revision, ProposalState::Draft)
                .await,
            Err(Error::Conflict(Clash::WrongState))
        ),
        "set_state: Open back to Draft is not in the table, WrongState",
    );
    let paused = src
        .set_state(&p.id, open.revision, ProposalState::Paused)
        .await;
    cx.ensure(
        paused
            .as_ref()
            .is_ok_and(|x| x.state == ProposalState::Paused),
        "set_state: Open to Paused",
    );
    let back = match paused {
        Ok(x) => src.set_state(&p.id, x.revision, ProposalState::Open).await,
        Err(e) => Err(e),
    };
    cx.ensure(
        back.is_ok_and(|x| x.state == ProposalState::Open),
        "set_state: Paused to Open",
    );
}
