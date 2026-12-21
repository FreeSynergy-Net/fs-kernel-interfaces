//! Read rules: roots, paging, the 12 sample files, sha256 against the bytes, owners, stat, honest capabilities.
//!
//! Pattern: Rule set (one function per rule, `Ok` or the reason).

use super::fixture::{
    Check, Fixture, all, read_all, read_range, refused, root_of, s, sha, walk, want,
};
use crate::blob_store::BlobOpts;
use crate::conformance::fixture::nm;
use crate::ctl::{Ctl, MemSource};
use crate::entry::{Kind, PageReq, RootKind};
use crate::error::Error;
use crate::facts::ByteCount;
use fs_types::PersonArt;
use std::sync::Arc;
use std::time::Duration;

pub(super) async fn roots_shape(fx: &Fixture) -> Check {
    let kinds = |v: Vec<crate::Root>| v.iter().map(|r| r.kind).collect::<Vec<_>>();
    let a = s(fx.anna.roots().await)?;
    for k in [RootKind::Mine, RootKind::Group, RootKind::Trash] {
        want(
            a.iter().any(|r| r.kind == k),
            &format!("anna has no root {k:?}"),
        )?;
    }
    want(
        a.iter()
            .any(|r| r.kind == RootKind::Mine && r.owner.art == PersonArt::Person),
        "Mine is not owned by a person",
    )?;
    want(
        a.iter()
            .any(|r| r.kind == RootKind::Group && r.owner.art == PersonArt::Group),
        "group folder is not owned by a group",
    )?;
    want(
        kinds(s(fx.ben.roots().await)?).contains(&RootKind::Group),
        "a member does not see the group folder",
    )?;
    want(
        !kinds(s(fx.fremd.roots().await)?).contains(&RootKind::Group),
        "a stranger sees the group folder",
    )
}

pub(super) async fn paging(fx: &Fixture) -> Check {
    let root = root_of(&*fx.anna, RootKind::Mine).await?;
    let big = s(fx.anna.list(&root, PageReq::first(100)).await)?;
    want(
        big.next.is_none() && !big.items.is_empty(),
        "one big page must be complete",
    )?;
    let paged = all(&*fx.anna, &root).await?;
    want(
        paged == big.items,
        "pages of size 2 differ from one big page",
    )?;
    let small = s(fx.anna.list(&root, PageReq::first(1)).await)?;
    want(
        small.items.len() == 1 && small.next.is_some(),
        "a page of size 1 must carry a cursor",
    )?;
    refused(
        fx.anna.list(&root, PageReq::first(0)).await,
        "page size 0",
        |e| matches!(e, Error::Invalid(_)),
    )
}

pub(super) async fn tree_files(fx: &Fixture) -> Check {
    let files: Vec<_> = walk(&*fx.anna)
        .await?
        .into_iter()
        .filter(|(_, e)| e.kind == Kind::File)
        .collect();
    want(
        files.len() == 15,
        &format!("sample has 15 files (12 + 3 images), found {}", files.len()),
    )?;
    let mut types: Vec<_> = files
        .iter()
        .filter_map(|(_, e)| e.media_type.as_ref().map(|m| m.0.clone()))
        .collect();
    types.sort();
    types.dedup();
    want(types.len() >= 8, "the sample files must be of mixed types")
}

pub(super) async fn file_sha256(fx: &Fixture) -> Check {
    for (path, e) in walk(&*fx.anna)
        .await?
        .into_iter()
        .filter(|(p, e)| e.kind == Kind::File && !p.starts_with("Papierkorb"))
    {
        let f = e.file_ref.as_ref().ok_or(format!("{path}: no file_ref"))?;
        let bytes = read_all(&*fx.anna, &e).await?;
        want(
            sha(&bytes) == f.sha256,
            &format!("{path}: sha256 does not match the bytes"),
        )?;
        want(
            e.size == Some(bytes.len() as u64),
            &format!("{path}: size does not match"),
        )?;
        let blob = s(fx.anna.open(&e.id, &Ctl::none()).await)?;
        want(
            read_range(&*blob, bytes.len() as u64, 2, 5).await? == bytes[2..7],
            &format!("{path}: range read is wrong"),
        )?;
        want(
            s(blob.read(bytes.len() as u64 + 9, 5).await)?.is_empty(),
            &format!("{path}: read behind the end must be empty"),
        )?;
    }
    Ok(())
}

pub(super) async fn owner_kinds(fx: &Fixture) -> Check {
    for (path, e) in walk(&*fx.anna).await? {
        let group = path.starts_with("Helfa");
        let right = if group {
            e.owner.art == PersonArt::Group
        } else {
            e.owner.art == PersonArt::Person
        };
        want(right, &format!("{path}: wrong owner kind"))?;
    }
    Ok(())
}

pub(super) async fn stat_matches(fx: &Fixture) -> Check {
    for (path, e) in walk(&*fx.anna).await? {
        want(
            s(fx.anna.stat(&e.id).await)? == e,
            &format!("{path}: stat differs from list"),
        )?;
    }
    Ok(())
}

/// `stat_by_ref`: a provider may not answer by reference (`Unsupported`); if it does, the answer is the facts of the
/// entry that has the reference, and a stranger gets `NotFound`, never the facts of what is not theirs.
pub(super) async fn stat_by_ref(fx: &Fixture) -> Check {
    for (path, e) in walk(&*fx.anna)
        .await?
        .into_iter()
        .filter(|(p, e)| e.kind == Kind::File && !p.starts_with("Papierkorb"))
    {
        let Some(f) = e.file_ref.as_ref() else {
            continue;
        };
        match fx.anna.stat_by_ref(f).await {
            Err(Error::Unsupported { .. }) => return Ok(()),
            Err(err) => return Err(format!("{path}: stat_by_ref failed: {err}")),
            Ok(facts) => {
                want(
                    facts.file_ref() == f && Some(facts.size().get()) == e.size,
                    &format!("{path}: stat_by_ref differs from stat (file or size)"),
                )?;
                want(
                    Some(facts.media_type()) == e.media_type.as_ref() && *facts.owner() == e.owner,
                    &format!("{path}: stat_by_ref differs from stat (media type or owner)"),
                )?;
            }
        }
        refused(
            fx.fremd.stat_by_ref(f).await,
            &format!("{path}: a stranger asks by reference"),
            |e| matches!(e, Error::NotFound(_) | Error::Unsupported { .. }),
        )?;
    }
    Ok(())
}

/// `open.by-ref`: a provider may not open by reference (`Unsupported`); if it does, the bytes are those of the entry that has the
/// reference (their sha256 is the reference), and a stranger gets `NotFound`, never the bytes of what is not theirs.
pub(super) async fn open_by_ref(fx: &Fixture) -> Check {
    for (path, e) in walk(&*fx.anna)
        .await?
        .into_iter()
        .filter(|(p, e)| e.kind == Kind::File && !p.starts_with("Papierkorb"))
    {
        let Some(f) = e.file_ref.as_ref() else {
            continue;
        };
        match fx.anna.open_by_ref(f, &Ctl::none()).await {
            Err(Error::Unsupported { .. }) => return Ok(()),
            Err(err) => return Err(format!("{path}: open_by_ref failed: {err}")),
            Ok(blob) => {
                let size = e.size.unwrap_or(0);
                let bytes = read_range(&*blob, size, 0, u64::MAX).await?;
                want(
                    sha(&bytes) == f.sha256,
                    &format!("{path}: open_by_ref bytes do not match the reference"),
                )?;
            }
        }
        refused(
            fx.fremd.open_by_ref(f, &Ctl::none()).await,
            &format!("{path}: a stranger opens by reference"),
            |e| matches!(e, Error::NotFound(_) | Error::Unsupported { .. }),
        )?;
    }
    Ok(())
}

/// `store.blob`: a provider may not store by content (`Unsupported`); if it does, the answer carries the sha256 of the bytes it READ (never
/// one the caller said), the size, and the same facts come back by reference for the asker only; the same bytes again answer the same
/// facts; a limit below the size is refused as `TooLarge` and leaves nothing; a stranger gets `NotFound` by reference.
pub(super) async fn store_blob(fx: &Fixture) -> Check {
    let bytes = b"store by content: the hash is the service's own".to_vec();
    let opts = BlobOpts::new(
        ByteCount::new(1024),
        Duration::from_secs(5),
        Duration::from_secs(30),
    );
    let facts = match fx
        .anna
        .store_blob(&mut MemSource::from(bytes.clone()), &opts, &Ctl::none())
        .await
    {
        Err(Error::Unsupported { .. }) => return Ok(()),
        other => s(other)?,
    };
    want(
        facts.file_ref().sha256 == sha(&bytes) && facts.size().get() == bytes.len() as u64,
        "store_blob: the facts do not hold the hash and the size of the bytes read",
    )?;
    let again = s(fx
        .anna
        .store_blob(&mut MemSource::from(bytes.clone()), &opts, &Ctl::none())
        .await)?;
    want(
        again == facts,
        "store_blob: the same bytes again answer other facts",
    )?;
    want(
        s(fx.anna.stat_by_ref(facts.file_ref()).await)? == facts,
        "store_blob: stat_by_ref does not give the stored facts back",
    )?;
    let blob = s(fx.anna.open_by_ref(facts.file_ref(), &Ctl::none()).await)?;
    want(
        read_range(&*blob, bytes.len() as u64, 0, u64::MAX).await? == bytes,
        "store_blob: open_by_ref gives other bytes",
    )?;
    refused(
        fx.fremd.stat_by_ref(facts.file_ref()).await,
        "a stranger asks for a stored blob by reference",
        |e| matches!(e, Error::NotFound(_) | Error::Unsupported { .. }),
    )?;
    let small = BlobOpts::new(
        ByteCount::new(4),
        Duration::from_secs(5),
        Duration::from_secs(30),
    );
    refused(
        fx.anna
            .store_blob(
                &mut MemSource::from(b"far over the limit".to_vec()),
                &small,
                &Ctl::none(),
            )
            .await,
        "a store over the limit",
        |e| matches!(e, Error::TooLarge),
    )?;
    Ok(())
}

pub(super) async fn caps_honest(fx: &Fixture) -> Check {
    let root = root_of(&*fx.anna, RootKind::Mine).await?;
    let c = fx.anna.capabilities();
    if !c.watch {
        refused(
            fx.anna.watch(&root, Arc::new(|_| {})).await,
            "watch without the flag",
            |e| matches!(e, Error::Unsupported { .. }),
        )?;
    }
    let dir = super::fixture::at(&*fx.anna, RootKind::Mine, "Dokumente").await?;
    let file = super::fixture::at(&*fx.anna, RootKind::Mine, "Dokumente/Notizen.md").await?;
    let keep = crate::entry::OnConflict::KeepBoth;
    let unsupported = |e: &Error| matches!(e, Error::Unsupported { .. });
    if !c.copy {
        refused(
            fx.anna.copy_to(&file.id, &dir.id, keep, &Ctl::none()).await,
            "copy without the flag",
            unsupported,
        )?;
    }
    if !c.rename {
        refused(
            fx.anna.rename(&file.id, &nm("x"), keep).await,
            "rename without the flag",
            unsupported,
        )?;
    }
    if !c.move_to {
        refused(
            fx.anna.move_to(&file.id, &dir.id, keep).await,
            "move without the flag",
            unsupported,
        )?;
    }
    if !c.create {
        refused(
            fx.anna.create(&dir.id, &nm("x"), Kind::Folder, keep).await,
            "create without the flag",
            unsupported,
        )?;
    }
    if !c.trash {
        refused(
            fx.anna.delete(&file.id, crate::entry::Delete::Trash).await,
            "trash without the flag",
            unsupported,
        )?;
    }
    if !c.delta_since {
        refused(
            fx.anna.changes(None).await,
            "changes without the flag",
            |e| matches!(e, Error::Unsupported { .. }),
        )?;
    }
    Ok(())
}

pub(super) async fn blob_range(fx: &Fixture) -> Check {
    let e = super::fixture::at(&*fx.anna, RootKind::Mine, "Dokumente/Notizen.md").await?;
    let bytes = read_all(&*fx.anna, &e).await?;
    let len = bytes.len() as u64;
    let blob = s(fx.anna.open(&e.id, &Ctl::none()).await)?;
    want(blob.entry() == &e, "Blob::entry is not the opened entry")?;
    super::big::big_file(fx).await?;
    let first = s(blob.read(0, u64::MAX).await)?;
    want(
        !first.is_empty()
            && first.len() as u64 <= len.min(crate::ctl::MAX_READ)
            && first == bytes[..first.len()],
        "read(0, u64::MAX) must answer a non-empty prefix of at most MAX_READ bytes",
    )?;
    for (offset, length) in [
        (0, 1),
        (3, 4),
        (len - 1, 1),
        (len - 2, 50),
        (5, 0),
        (0, u64::MAX),
        (3, u64::MAX),
    ] {
        let from = usize::try_from(offset.min(len)).unwrap_or(0);
        let to = usize::try_from(offset.saturating_add(length).min(len)).unwrap_or(0);
        let got = read_range(&*blob, len, offset, length).await?;
        want(
            got == bytes[from..to],
            &format!("range ({offset}, {length}) is wrong"),
        )?;
    }
    for offset in [len, len + 1, u64::MAX] {
        want(
            s(blob.read(offset, 10).await)?.is_empty(),
            &format!("read at {offset} (end or behind it) must be empty"),
        )?;
    }
    Ok(())
}
