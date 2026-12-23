//! Rules of `parent_of` and `place_of`: they follow trash, restore and move, and never tell a stranger more than "missing".
//!
//! Pattern: Rule set. A provider that answers `Unsupported` passes (the methods are optional).

use super::fixture::{Check, Fixture, at, record, s, want};
use crate::entry::{Delete, OnConflict, RootKind};
use crate::error::Error;
use crate::ids::EntryId;
use crate::place::{Parent, Place};
use crate::provider::StorageProvider;
use fs_kernel_fixture_kit::Report;

fn unsupported<T>(r: &crate::error::Result<T>) -> bool {
    matches!(r, Err(Error::Unsupported { .. }))
}

fn kind_of<T>(r: &crate::error::Result<T>) -> String {
    match r {
        Ok(_) => "answer".to_owned(),
        Err(Error::NotFound(_)) => "not-found".to_owned(),
        Err(e) => format!("{e:?}").chars().take(12).collect(),
    }
}

pub(super) async fn place_flips(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let f = at(p, RootKind::Mine, "Dokumente/Lebenslauf.pdf").await?;
    let first = p.place_of(&f.id).await;
    if unsupported(&first) {
        return Ok(());
    }
    want(s(first)? == Place::Live, "a live entry is not Live")?;
    s(p.delete(&f.id, Delete::Trash).await)?;
    want(
        s(p.place_of(&f.id).await)? == Place::Trash,
        "a trashed entry is not Trash",
    )?;
    s(p.restore(&f.id, None, OnConflict::Fail).await)?;
    want(
        s(p.place_of(&f.id).await)? == Place::Live,
        "a restored entry is not Live",
    )
}

pub(super) async fn parent_follows_move(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let f = at(p, RootKind::Mine, "Dokumente/Lebenslauf.pdf").await?;
    let dir = at(p, RootKind::Mine, "Dokumente").await?;
    let first = p.parent_of(&f.id).await;
    if unsupported(&first) {
        return Ok(());
    }
    want(s(first)? == Parent::Of(dir.id), "parent is not the folder")?;
    let bild = at(p, RootKind::Mine, "Bilder").await?;
    s(p.move_to(&f.id, &bild.id, OnConflict::Fail).await)?;
    want(
        s(p.parent_of(&f.id).await)? == Parent::Of(bild.id),
        "parent did not follow the move",
    )
}

pub(super) async fn root_top(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let root = super::fixture::root_of(p, RootKind::Mine).await?;
    let got = p.parent_of(&root).await;
    if unsupported(&got) {
        return Ok(());
    }
    want(s(got)? == Parent::Root(root), "a root's top is not Root")
}

pub(super) async fn unseen_like_missing(fx: &Fixture) -> Check {
    let f = at(&*fx.anna, RootKind::Mine, "Dokumente/Lebenslauf.pdf").await?;
    let gone = EntryId("no-such-entry".to_owned());
    let q: &dyn StorageProvider = &*fx.fremd;
    let (a, b) = (q.parent_of(&f.id).await, q.parent_of(&gone).await);
    if !unsupported(&a) {
        want(
            kind_of(&a) == kind_of(&b),
            "parent_of: an unseen entry answers unlike a missing one",
        )?;
    }
    let (a, b) = (q.place_of(&f.id).await, q.place_of(&gone).await);
    if unsupported(&a) {
        return Ok(());
    }
    want(
        kind_of(&a) == kind_of(&b),
        "place_of: an unseen entry answers unlike a missing one",
    )
}

/// The four rows, each on a fresh fixture.
pub(super) async fn run_rows(r: &mut Report, make: &dyn Fn() -> Fixture) {
    record(r, "place.flips", place_flips(&make()).await);
    record(r, "parent.follows-move", parent_follows_move(&make()).await);
    record(r, "parent.root-top", root_top(&make()).await);
    record(
        r,
        "place.unseen-like-missing",
        unseen_like_missing(&make()).await,
    );
}
