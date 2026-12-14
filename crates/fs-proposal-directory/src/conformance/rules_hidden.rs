//! Reading and writing what the person may NOT read: the draft of another person is not found, and nobody can
//! learn that a hidden proposal exists from the kind of error (`NotFound`, never `Forbidden`).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{
    Audience, BasicValue, Error, ProposalPatch, ProposalQuery, ProposalState, Text,
};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (alice, bob) = (person("alice"), person("bob"));
    if !cx
        .sit(&alice, "hidden: the fixture cannot seat a person")
        .await
    {
        return;
    }
    let draft = cx.created(&alice, Audience::Public, "hidden").await;
    let circle = cx
        .opened(&alice, Audience::Recipients(Vec::new()), "hidden")
        .await;
    let (Some(draft), Some(circle)) = (draft, circle) else {
        return;
    };
    if !cx.sit(&bob, "hidden: a second person").await {
        return;
    }
    let src = cx.source();
    cx.ensure(
        matches!(src.get(&draft.id).await, Err(Error::NotFound)),
        "get: a draft of another person is NotFound",
    );
    let query = ProposalQuery {
        state: Some(ProposalState::Draft),
        attributed_to: Some(alice.clone()),
        ..ProposalQuery::default()
    };
    cx.ensure(
        src.search(&query, None, 50)
            .await
            .is_ok_and(|s| s.items.iter().all(|p| p.id != draft.id)),
        "search: a draft of another person is absent",
    );
    for (label, p) in [("a draft", &draft), ("a closed circle", &circle)] {
        let patch = ProposalPatch {
            name: Text::parse("zzconf probe").ok(),
            ..ProposalPatch::default()
        };
        cx.ensure(
            matches!(
                src.edit(&p.id, p.revision, patch).await,
                Err(Error::NotFound)
            ),
            &format!(
                "edit: a proposal the person may not read is NotFound, not Forbidden ({label})"
            ),
        );
        cx.ensure(
            matches!(
                src.set_state(&p.id, p.revision, ProposalState::Closed)
                    .await,
                Err(Error::NotFound)
            ),
            &format!(
                "set_state: a proposal the person may not read is NotFound, not Forbidden ({label})"
            ),
        );
        cx.ensure(
            matches!(
                src.delete_draft(&p.id, p.revision).await,
                Err(Error::NotFound)
            ),
            &format!(
                "delete_draft: a proposal the person may not read is NotFound, not Forbidden ({label})"
            ),
        );
    }
}
