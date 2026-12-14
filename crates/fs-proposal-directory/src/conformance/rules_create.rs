//! Writing: `create` and `edit`.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{BasicValue, Clash, Error, ProposalPatch, ProposalState, Revision, Text};

pub(super) async fn rules(cx: &mut Cx<'_>) {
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
