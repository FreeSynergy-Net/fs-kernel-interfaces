//! Writing: the Null object (a provider without the write capabilities) and the order of the write groups.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, offers};
use super::scenes::person;
use super::{rules_create, rules_delete, rules_hidden, rules_others, rules_state, rules_terminal};
use crate::proposals_v1::{Error, ProposalPatch, ProposalState, Revision};

/// The answer is the Null object's: unsupported.
fn is_unsupported<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::Unsupported { .. }))
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (alice, bob) = (person("alice"), person("bob"));
    if !cx
        .sit(&alice, "write: the fixture cannot seat a person")
        .await
    {
        return;
    }
    let src = cx.source();
    let caps = src.capabilities();
    if !offers(&caps, "proposal.write") {
        let d = cx.draft(&alice);
        let id = cx.iri("none");
        cx.ensure(
            is_unsupported(&src.create(d).await),
            "null object: create without proposal.write is Unsupported",
        );
        cx.ensure(
            is_unsupported(&src.edit(&id, Revision(1), ProposalPatch::default()).await),
            "null object: edit without proposal.write is Unsupported",
        );
        cx.ensure(
            is_unsupported(&src.delete_draft(&id, Revision(1)).await),
            "null object: delete_draft without proposal.write is Unsupported",
        );
    }
    if !offers(&caps, "proposal.state") {
        let id = cx.iri("none");
        cx.ensure(
            is_unsupported(&src.set_state(&id, Revision(1), ProposalState::Open).await),
            "null object: set_state without proposal.state is Unsupported",
        );
    }
    if !(offers(&caps, "proposal.write") && offers(&caps, "proposal.state")) {
        return;
    }
    rules_create::rules(cx).await;
    rules_state::rules(cx).await;
    rules_terminal::rules(cx).await;
    rules_delete::rules(cx).await;
    rules_others::rules(cx, &bob).await;
    rules_hidden::rules(cx).await;
}
