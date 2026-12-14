//! The bookings of `IntentQuantity`: idempotent per key, all or nothing, release, states of the proposal.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, offers};
use super::scenes::{person, pieces};
use crate::proposals_v1::{
    Audience, Clash, Error, IntentQuantity, Key, PositionId, Proposal, ProposalState, Reference,
};

fn key(cx: &mut Cx<'_>, n: u16) -> Key {
    Key {
        offer: cx.iri("offer"),
        position: PositionId::new(n).expect("position number of a rule"),
    }
}

/// How much is booked at the proposal now, as the source says it.
async fn committed(cx: &Cx<'_>, p: &Proposal) -> Option<crate::proposals_v1::Measure> {
    cx.source().get(&p.id).await.ok().map(|g| g.committed)
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let alice = person("alice");
    let Some(q) = cx.fx.quantity() else {
        cx.skip("quantity: the fixture offers no IntentQuantity");
        return;
    };
    if !cx
        .sit(&alice, "quantity: the fixture cannot seat a person")
        .await
    {
        return;
    }
    let caps = cx.source().capabilities();
    if !(offers(&caps, "proposal.write") && offers(&caps, "proposal.state")) {
        cx.skip("quantity: needs a provider that can create and open proposals");
        return;
    }
    let Some(p) = cx.opened(&alice, Audience::Public, "quantity").await else {
        return;
    };
    let at: Reference = p.primary.id.clone();
    let (k1, k2, k3) = (key(cx, 1), key(cx, 2), key(cx, 3));
    let first = q.commit(&at, &k1, &pieces("2")).await;
    cx.ensure(
        first
            .as_ref()
            .is_ok_and(|b| b.key == k1 && b.intent == at && b.amount == pieces("2")),
        "commit: books the amount under the key",
    );
    cx.ensure(
        q.booked(&k1).await.is_ok_and(|b| b == first.clone().ok()),
        "booked: returns the booking of the key",
    );
    cx.ensure(
        committed(cx, &p).await == Some(pieces("2")),
        "committed: derived from the bookings",
    );
    cx.ensure(
        q.commit(&at, &k1, &pieces("2")).await.ok() == first.ok(),
        "commit: the same key with the same values is a success and the same booking",
    );
    cx.ensure(
        matches!(
            q.commit(&at, &k1, &pieces("1")).await,
            Err(Error::Conflict(Clash::HoldMismatch))
        ),
        "commit: the same key with other values is HoldMismatch",
    );
    cx.ensure(
        committed(cx, &p).await == Some(pieces("2")),
        "commit: a refused booking changes nothing",
    );
    cx.ensure(
        q.commit(&at, &k2, &pieces("3")).await.is_ok(),
        "commit: up to the full amount is allowed",
    );
    cx.ensure(
        matches!(
            q.commit(&at, &k3, &pieces("1")).await,
            Err(Error::Conflict(Clash::NotEnough { .. }))
        ),
        "commit: more than is left is NotEnough",
    );
    cx.ensure(
        q.booked(&k3).await.is_ok_and(|b| b.is_none()),
        "commit: NotEnough books nothing",
    );
    cx.ensure(q.release(&k1).await.is_ok(), "release: frees a booking");
    cx.ensure(
        q.booked(&k1).await.is_ok_and(|b| b.is_none()),
        "release: the key is not booked any more",
    );
    cx.ensure(
        q.release(&k1).await.is_ok(),
        "release: a key that is not booked is a success",
    );
    cx.ensure(
        q.commit(&at, &k3, &pieces("2")).await.is_ok(),
        "release: the freed amount can be booked again",
    );
    states(cx, q.as_ref(), &alice).await;
}

async fn states(cx: &mut Cx<'_>, q: &dyn IntentQuantity, alice: &crate::proposals_v1::PersonRef) {
    let k = key(cx, 1);
    let missing = cx.iri("missing");
    cx.ensure(
        matches!(
            q.commit(&missing, &k, &pieces("1")).await,
            Err(Error::NotFound)
        ),
        "commit: an unknown intent is NotFound",
    );
    if let Some(d) = cx.created(alice, Audience::Public, "quantity states").await {
        cx.ensure(
            matches!(
                q.commit(&d.primary.id, &k, &pieces("1")).await,
                Err(Error::Conflict(Clash::WrongState))
            ),
            "commit: a draft is not open, WrongState",
        );
    }
    let Some(o) = cx.opened(alice, Audience::Public, "quantity states").await else {
        return;
    };
    let paused = cx
        .source()
        .set_state(&o.id, o.revision, ProposalState::Paused)
        .await;
    cx.ensure(paused.is_ok(), "quantity states: setup, pause the proposal");
    cx.ensure(
        matches!(
            q.commit(&o.primary.id, &k, &pieces("1")).await,
            Err(Error::Conflict(Clash::WrongState))
        ),
        "commit: a paused proposal is WrongState",
    );
    cx.ensure(
        q.booked(&k).await.is_ok_and(|b| b.is_none()),
        "commit: WrongState books nothing",
    );
}
