//! Writing: `create`, `edit`, `set_state`, `delete_draft`, who may write, and the Null object.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, offers};
use super::scenes::person;
use crate::proposals_v1::{
    Audience, BasicValue, Clash, Error, ProposalPatch, ProposalState, Revision, Text,
};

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
    create_and_edit(cx).await;
    states(cx).await;
    deletes(cx).await;
    others(cx, &bob).await;
}

async fn create_and_edit(cx: &mut Cx<'_>) {
    let alice = person("alice");
    let src = cx.source();
    let d = cx.draft(&alice);
    let made = src.create(d.clone()).await;
    cx.ensure(
        made.as_ref().is_ok_and(|p| {
            p.state == ProposalState::Draft
                && p.attributed_to == alice
                && p.name == d.name
                && p.terms == d.terms
                && p.primary == d.primary
                && p.committed.value.is_zero()
        }),
        "create: a Draft with the fields of the draft and nothing booked",
    );
    let Ok(p) = made else { return };
    cx.ensure(
        src.get(&p.id).await.is_ok_and(|g| g == p),
        "create: get returns what create returned",
    );
    let patch = ProposalPatch {
        name: Text::parse("zzconf changed").ok(),
        ..ProposalPatch::default()
    };
    let edited = src.edit(&p.id, p.revision, patch.clone()).await;
    cx.ensure(
        edited
            .as_ref()
            .is_ok_and(|e| e.revision > p.revision && Some(&e.name) == patch.name.as_ref()),
        "edit: the change is applied and the revision rises",
    );
    cx.ensure(
        matches!(
            src.edit(&p.id, p.revision, patch.clone()).await,
            Err(Error::Conflict(Clash::StaleRevision))
        ),
        "edit: an old base is StaleRevision",
    );
    let gone = cx.iri("gone");
    cx.ensure(
        matches!(
            src.edit(&gone, Revision(1), patch).await,
            Err(Error::NotFound)
        ),
        "edit: an unknown id is NotFound",
    );
}

async fn states(cx: &mut Cx<'_>) {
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

async fn deletes(cx: &mut Cx<'_>) {
    let alice = person("alice");
    let src = cx.source();
    if let Some(p) = cx.created(&alice, Audience::Public, "delete_draft").await {
        cx.ensure(
            matches!(
                src.delete_draft(&p.id, Revision(p.revision.0 + 40)).await,
                Err(Error::Conflict(Clash::StaleRevision))
            ),
            "delete_draft: a wrong base is StaleRevision",
        );
        cx.ensure(
            src.delete_draft(&p.id, p.revision).await.is_ok(),
            "delete_draft: a draft goes",
        );
        cx.ensure(
            matches!(src.get(&p.id).await, Err(Error::NotFound)),
            "delete_draft: the deleted draft is NotFound",
        );
    }
    if let Some(o) = cx.opened(&alice, Audience::Public, "delete_draft").await {
        cx.ensure(
            matches!(
                src.delete_draft(&o.id, o.revision).await,
                Err(Error::Conflict(Clash::WrongState))
            ),
            "delete_draft: an open proposal is WrongState",
        );
        cx.ensure(
            src.get(&o.id).await.is_ok(),
            "delete_draft: the open proposal stays",
        );
    }
}

async fn others(cx: &mut Cx<'_>, bob: &crate::proposals_v1::PersonRef) {
    let alice = person("alice");
    let Some(p) = cx.opened(&alice, Audience::Public, "other person").await else {
        return;
    };
    if !cx.sit(bob, "write: a second person").await {
        return;
    }
    let src = cx.source();
    let d = cx.draft(&alice);
    let forged = src.create(d).await;
    cx.ensure(
        matches!(forged, Err(Error::Forbidden { .. })),
        "create: for somebody else is Forbidden",
    );
    let patch = ProposalPatch {
        name: Text::parse("zzconf stolen").ok(),
        ..ProposalPatch::default()
    };
    cx.ensure(
        matches!(
            src.edit(&p.id, p.revision, patch).await,
            Err(Error::Forbidden { .. })
        ),
        "edit: another person may not change it, Forbidden",
    );
    cx.ensure(
        matches!(
            src.set_state(&p.id, p.revision, ProposalState::Closed)
                .await,
            Err(Error::Forbidden { .. })
        ),
        "set_state: another person may not change it, Forbidden",
    );
    cx.ensure(
        matches!(
            src.delete_draft(&p.id, p.revision).await,
            Err(Error::Forbidden { .. })
        ),
        "delete_draft: another person may not delete it, Forbidden",
    );
}
