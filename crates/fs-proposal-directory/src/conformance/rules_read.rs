//! Reading: the capability list, `get`, who may read what, `search` (filters, order, paging).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, offers};
use super::scenes::person;
use crate::proposals_v1::{
    Audience, Error, PageCursor, PersonRef, Proposal, ProposalQuery, ProposalState,
};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (alice, bob) = (person("alice"), person("bob"));
    if !cx
        .sit(&alice, "read: the fixture cannot seat a person")
        .await
    {
        return;
    }
    let src = cx.source();
    cx.ensure(
        offers(&src.capabilities(), "proposal.read"),
        "capabilities: proposal.read is offered",
    );
    let missing = cx.iri("missing");
    cx.ensure(
        matches!(src.get(&missing).await, Err(Error::NotFound)),
        "get: an unknown id is NotFound",
    );
    let caps = src.capabilities();
    if !(offers(&caps, "proposal.write") && offers(&caps, "proposal.state")) {
        cx.skip("read: visibility and search need a provider that can create and open proposals");
        return;
    }
    let hidden = cx
        .opened(&alice, Audience::Recipients(Vec::new()), "visibility")
        .await;
    let shown = cx.opened(&alice, Audience::Public, "visibility").await;
    let draft = cx.created(&alice, Audience::Public, "search").await;
    let (Some(hidden), Some(shown), Some(draft)) = (hidden, shown, draft) else {
        return;
    };
    cx.ensure(
        src.get(&hidden.id).await.is_ok_and(|p| p.id == hidden.id),
        "get: the owner reads their proposal",
    );
    search_rules(cx, &alice, &bob, [&hidden, &shown, &draft]).await;
}

/// `search` and who may read: the owner, then a second person.
async fn search_rules(
    cx: &mut Cx<'_>,
    alice: &PersonRef,
    bob: &PersonRef,
    [hidden, shown, draft]: [&Proposal; 3],
) {
    let src = cx.source();
    let open_alice = ProposalQuery {
        state: Some(ProposalState::Open),
        attributed_to: Some(alice.clone()),
        ..ProposalQuery::default()
    };
    let mine = src.search(&open_alice, None, 50).await;
    let pos = |ids: &[crate::proposals_v1::Reference], id| ids.iter().position(|i| i == id);
    let ids: Vec<_> = mine
        .iter()
        .flat_map(|p| p.items.iter().map(|p| p.id.clone()))
        .collect();
    cx.ensure(
        pos(&ids, &hidden.id).is_some() && pos(&ids, &shown.id).is_some(),
        "search: the owner finds their open proposals",
    );
    cx.ensure(
        pos(&ids, &shown.id) < pos(&ids, &hidden.id),
        "search: newest first",
    );
    let drafts = src
        .search(
            &ProposalQuery {
                state: Some(ProposalState::Draft),
                ..ProposalQuery::default()
            },
            None,
            50,
        )
        .await;
    cx.ensure(
        drafts.as_ref().is_ok_and(|d| {
            d.items.iter().all(|p| p.state == ProposalState::Draft)
                && d.items.iter().any(|p| p.id == draft.id)
        }),
        "search: the state filter narrows",
    );
    let first = src.search(&open_alice, None, 1).await;
    cx.ensure(
        first
            .as_ref()
            .is_ok_and(|p| p.items.len() == 1 && p.next.is_some()),
        "search: the limit is kept and a next cursor says there is more",
    );
    let cursor: Option<PageCursor> = first.as_ref().ok().and_then(|p| p.next.clone());
    let second = src.search(&open_alice, cursor, 1).await;
    cx.ensure(
        match (&first, &second) {
            (Ok(a), Ok(b)) => b.items.len() == 1 && b.items[0].id != a.items[0].id,
            _ => false,
        },
        "search: the cursor leads to the next page",
    );
    if !cx.sit(bob, "read: visibility for a second person").await {
        return;
    }
    let src = cx.source();
    cx.ensure(
        matches!(src.get(&hidden.id).await, Err(Error::NotFound)),
        "get: a proposal the person may not read is NotFound",
    );
    cx.ensure(
        src.get(&shown.id).await.is_ok_and(|p| p.id == shown.id),
        "get: a public open proposal is readable by others",
    );
    let seen = src.search(&open_alice, None, 50).await;
    cx.ensure(
        seen.as_ref().is_ok_and(|s| {
            s.items.iter().any(|p| p.id == shown.id) && s.items.iter().all(|p| p.id != hidden.id)
        }),
        "search: only what the person may read",
    );
}
