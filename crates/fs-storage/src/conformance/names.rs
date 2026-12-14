//! Path and link rules (security): no traversal in a path, a link is never followed. (A bad single name cannot reach a
//! provider: `EntryName::new` refuses it, tested in `tests/names.rs`.)
//!
//! Pattern: Rule set.

use super::fixture::{Check, Fixture, all, at, invalid_name, link, nm, refused, root_of, s, want};
use crate::ctl::{Ctl, MemSource};
use crate::entry::{Delete, Kind, OnConflict, PageReq, RootKind, WriteOpts};

pub(super) async fn traversal(fx: &Fixture) -> Check {
    let root = root_of(&*fx.anna, RootKind::Mine).await?;
    let paths = [
        "..",
        "Dokumente/..",
        "Dokumente/../Bilder",
        "Dokumente/../../Helfa",
        "/Dokumente",
        "Dokumente//Notizen.md",
        "Dokumente\\..\\Bilder",
        "Dokumente/\0",
        "./Dokumente",
    ];
    for p in paths {
        refused(
            fx.anna.resolve_path(&root, p).await,
            &format!("path {p:?}"),
            invalid_name,
        )?;
    }
    s(fx.anna.resolve_path(&root, "Dokumente/Notizen.md").await).map(|_| ())
}

pub(super) async fn links(fx: &Fixture) -> Check {
    let root = root_of(&*fx.anna, RootKind::Mine).await?;
    let ln = all(&*fx.anna, &root)
        .await?
        .into_iter()
        .find(|e| e.kind == Kind::Link)
        .ok_or("the sample has no link")?;
    let group = at(&*fx.anna, RootKind::Group, "").await?;
    let before = all(&*fx.anna, &group.id).await?;
    refused(
        fx.anna.list(&ln.id, PageReq::first(10)).await,
        "list a link",
        link,
    )?;
    refused(
        fx.anna.open(&ln.id, &Ctl::none()).await,
        "open a link",
        link,
    )?;
    refused(
        fx.anna
            .resolve_path(&root, &format!("{}/Regeln/Konfliktstufen.md", ln.name))
            .await,
        "walk through a link",
        link,
    )?;
    let o = WriteOpts {
        generator: None,
        on_conflict: OnConflict::Fail,
        media_type: None,
    };
    refused(
        fx.anna
            .write(
                &ln.id,
                &nm("x.txt"),
                &mut MemSource::from(vec![1]),
                o,
                &Ctl::none(),
            )
            .await,
        "write through a link",
        link,
    )?;
    let dok = at(&*fx.anna, RootKind::Mine, "Dokumente").await?;
    let copy = s(fx
        .anna
        .copy_to(&ln.id, &dok.id, OnConflict::Fail, &Ctl::none())
        .await)?;
    want(copy.kind == Kind::Link, "a copied link must stay a link")?;
    s(fx.anna.delete(&ln.id, Delete::Purge).await)?;
    s(fx.anna.delete(&copy.id, Delete::Purge).await)?;
    want(
        all(&*fx.anna, &group.id).await? == before,
        "copy or delete of a link touched the target",
    )
}
