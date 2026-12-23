//! `replace` rules (ADR 0070, addendum 2026-12-23): an edit by id against an expected revision. They run only for a provider
//! whose capabilities offer `replace`; one that does not must answer `Unsupported` (`caps.honest`).
//!
//! Pattern: Rule set. Row 1: of two replaces with the same `expect` exactly one wins and the other gets `RevisionConflict` with the
//! revision that is current now. Row 2: a wrong revision writes nothing (bytes and etag stay). Row 3: a link or a folder is refused.

use super::fixture::{Check, Fixture, all, at, read_all, record, refused, s, walk, want};
use crate::ctl::{Ctl, MemSource};
use crate::entry::{Kind, RootKind};
use crate::error::Error;
use crate::provider::StorageProvider;
use fs_kernel_fixture_kit::Report;

const NOTES: &str = "Dokumente/Notizen.md";

async fn replace(
    p: &dyn StorageProvider,
    id: &crate::ids::EntryId,
    expect: &str,
    bytes: &[u8],
) -> crate::error::Result<crate::entry::Entry> {
    p.replace(
        id,
        expect,
        &mut MemSource::from(bytes.to_vec()),
        &Ctl::none(),
    )
    .await
}

fn revision(e: &crate::entry::Entry) -> std::result::Result<String, String> {
    e.etag
        .clone()
        .ok_or_else(|| "a file has no revision (etag)".to_owned())
}

pub(super) async fn revision_race(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let file = at(p, RootKind::Mine, NOTES).await?;
    let first = revision(&file)?;
    let won = s(replace(p, &file.id, &first, b"first writer").await)?;
    want(
        read_all(p, &won).await? == b"first writer",
        "the winner's bytes are not there",
    )?;
    let now = revision(&won)?;
    want(now != first, "the revision did not change with the bytes")?;
    want(
        revision(&s(p.stat(&file.id).await)?)? == now,
        "stat does not show the revision the replace answered",
    )?;
    match replace(p, &file.id, &first, b"second writer").await {
        Err(Error::RevisionConflict { current }) => want(
            current == now,
            &format!("the conflict carries {current:?}, not the current revision {now:?}"),
        )?,
        Err(e) => return Err(format!("the second writer got {e}, not RevisionConflict")),
        Ok(_) => return Err("both writers with the same revision won".to_owned()),
    }
    want(
        read_all(p, &s(p.stat(&file.id).await)?).await? == b"first writer",
        "the loser changed the bytes",
    )?;
    // With the current revision the next edit works (the id and the name stay).
    let again = s(replace(p, &file.id, &now, b"third").await)?;
    want(
        again.id == file.id && again.name == file.name,
        "a replace changed the id or the name",
    )
}

pub(super) async fn wrong_revision(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let file = at(p, RootKind::Mine, NOTES).await?;
    let bytes = read_all(p, &file).await?;
    for wrong in ["not-a-revision", ""] {
        refused(
            replace(p, &file.id, wrong, b"must not land").await,
            "wrong revision",
            |e| matches!(e, Error::RevisionConflict { .. }),
        )?;
        let after = s(p.stat(&file.id).await)?;
        want(
            after.etag == file.etag,
            "a refused replace changed the revision",
        )?;
        want(
            read_all(p, &after).await? == bytes,
            "a refused replace changed the bytes",
        )?;
    }
    Ok(())
}

pub(super) async fn only_files(fx: &Fixture) -> Check {
    let p = &*fx.anna;
    let link = walk(p)
        .await?
        .into_iter()
        .map(|(_, e)| e)
        .find(|e| e.kind == Kind::Link)
        .ok_or("the sample has no link")?;
    let dir = at(p, RootKind::Mine, "Dokumente").await?;
    let before = all(p, &dir.id).await?;
    refused(
        replace(p, &link.id, &link.etag.clone().unwrap_or_default(), b"x").await,
        "replace of a link",
        |e| matches!(e, Error::LinkNotFollowed(_)),
    )?;
    refused(
        replace(p, &dir.id, &dir.etag.clone().unwrap_or_default(), b"x").await,
        "replace of a folder",
        |e| matches!(e, Error::Invalid(_)),
    )?;
    want(
        all(p, &dir.id).await? == before && s(p.stat(&link.id).await)? == link,
        "a refused replace changed the tree",
    )
}

/// The rows, only for a provider whose capabilities offer `replace`.
pub(super) async fn run_rows(r: &mut Report, make: &dyn Fn() -> Fixture) {
    if !make().anna.capabilities().replace {
        return;
    }
    record(r, "replace.revision-race", revision_race(&make()).await);
    record(r, "replace.wrong-revision", wrong_revision(&make()).await);
    record(r, "replace.only-files", only_files(&make()).await);
}
