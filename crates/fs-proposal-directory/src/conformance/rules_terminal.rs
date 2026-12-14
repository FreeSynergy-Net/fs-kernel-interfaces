//! Writing: the state table. Closed and withdrawn are terminal, a draft only goes to open, a paused proposal may
//! be closed or withdrawn.
//!
//! Pattern: State (the table of draft 3.3 checked transition by transition) + Template method.

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{Audience, Clash, Error, Proposal, ProposalState};

const EVERY: [ProposalState; 5] = [
    ProposalState::Draft,
    ProposalState::Open,
    ProposalState::Paused,
    ProposalState::Closed,
    ProposalState::Withdrawn,
];

/// An open proposal of alice that went on through `steps`; the seat must be alice.
async fn reach(cx: &mut Cx<'_>, steps: &[ProposalState], rule: &str) -> Option<Proposal> {
    let mut p = cx.opened(&person("alice"), Audience::Public, rule).await?;
    for to in steps {
        let moved = cx.source().set_state(&p.id, p.revision, *to).await;
        cx.ensure(moved.is_ok(), &format!("{rule}: setup, go to {to:?}"));
        p = moved.ok()?;
    }
    Some(p)
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let alice = person("alice");
    for to in [
        ProposalState::Paused,
        ProposalState::Closed,
        ProposalState::Withdrawn,
    ] {
        let Some(d) = cx.created(&alice, Audience::Public, "set_state").await else {
            return;
        };
        let got = cx.source().set_state(&d.id, d.revision, to).await;
        cx.ensure(
            matches!(got, Err(Error::Conflict(Clash::WrongState))),
            &format!("set_state: Draft to {to:?} is not in the table, WrongState"),
        );
    }
    for (end, label) in [
        (ProposalState::Closed, "Closed"),
        (ProposalState::Withdrawn, "Withdrawn"),
    ] {
        let Some(p) = reach(cx, &[end], "set_state").await else {
            return;
        };
        for to in EVERY {
            let got = cx.source().set_state(&p.id, p.revision, to).await;
            cx.ensure(
                matches!(got, Err(Error::Conflict(Clash::WrongState))),
                &format!("set_state: {label} is terminal, to {to:?} is WrongState"),
            );
        }
    }
    for (to, label) in [
        (ProposalState::Closed, "Closed"),
        (ProposalState::Withdrawn, "Withdrawn"),
    ] {
        let Some(p) = reach(cx, &[ProposalState::Paused], "set_state").await else {
            return;
        };
        let got = cx.source().set_state(&p.id, p.revision, to).await;
        cx.ensure(
            got.is_ok_and(|x| x.state == to),
            &format!("set_state: Paused to {label}"),
        );
    }
}
