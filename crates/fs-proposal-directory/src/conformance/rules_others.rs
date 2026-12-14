//! Writing by a second person: a proposal the person may READ but not change is `Forbidden`.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{
    Audience, BasicValue, Error, PersonRef, ProposalPatch, ProposalState, Text,
};

pub(super) async fn rules(cx: &mut Cx<'_>, bob: &PersonRef) {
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
