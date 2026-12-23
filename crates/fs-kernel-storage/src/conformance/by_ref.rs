//! The rule `stat.by-ref.own-first`: which file answers when several share one reference.
//!
//! Pattern: Test fixture (one scenario on the shared fixture).

use super::fixture::{Check, Fixture, s, want};
use crate::ctl::Ctl;
use crate::entry::{OnConflict, RootKind};
use crate::error::Error;

/// `stat.by-ref.own-first`: Anna owns a copy of bytes that also lie in the group folder she sees; asked by reference,
/// the owner in the answer is Anna, never the group (the asker's OWN file comes first). Asked by the operator (who owns
/// neither copy and sees both), the answer is the file with the smaller entry id, the same on every call.
pub(super) async fn own_first(fx: &Fixture) -> Check {
    let shared = super::fixture::at(&*fx.anna, RootKind::Group, "Regeln/Konfliktstufen.md").await?;
    let Some(f) = shared.file_ref.clone() else {
        return Err("the shared sample file has no reference".to_owned());
    };
    let folder = super::fixture::at(&*fx.anna, RootKind::Mine, "Dokumente").await?;
    let copy = s(fx
        .anna
        .copy_to(&shared.id, &folder.id, OnConflict::Fail, &Ctl::none())
        .await)?;
    if copy.file_ref.as_ref() != Some(&f) {
        return Err("a copy has another reference than its source".to_owned());
    }
    let facts = match fx.anna.stat_by_ref(&f).await {
        Err(Error::Unsupported { .. }) => return Ok(()),
        other => s(other)?,
    };
    want(
        *facts.owner() == copy.owner && copy.owner != shared.owner,
        "asked by reference, Anna is not told that she owns her own copy",
    )?;
    let first = if shared.id < copy.id { &shared } else { &copy };
    for _ in 0..2 {
        let facts = s(fx.operator.stat_by_ref(&f).await)?;
        want(
            *facts.owner() == first.owner,
            "two visible copies: the answer is not the file with the smaller entry id",
        )?;
    }
    Ok(())
}
