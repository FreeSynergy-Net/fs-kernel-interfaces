//! Writing: `delete_draft`.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::person;
use crate::proposals_v1::{Audience, Clash, Error, Revision};

pub(super) async fn rules(cx: &mut Cx<'_>) {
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
    // The contract has no call that puts an agreement on a draft (`agreements_v1` is another crate), so the rule
    // "delete_draft of a draft with an agreement is WrongState" cannot be driven through the traits yet.
    cx.skip(
        "delete_draft: a draft with an agreement is WrongState - skipped, no trait call makes an agreement on a draft",
    );
}
