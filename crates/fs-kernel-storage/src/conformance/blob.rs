//! The by-reference rules: open by reference and store by content (`open.by-ref`, `store.blob`).
//!
//! Pattern: Rule set (one function per rule, `Ok` or the reason).

use super::fixture::{Check, Fixture, read_range, refused, s, sha, walk, want};
use crate::blob_store::BlobOpts;
use crate::ctl::{ByteSource, Ctl, MemSource};
use crate::entry::Kind;
use crate::error::{Error, Result};
use crate::facts::ByteCount;
use async_trait::async_trait;
use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use std::fmt::Write;
use std::time::Duration;

/// A reference to `bytes` as the provider would make it (the reference is the checksum), for bytes that may never have been stored.
fn ref_of(bytes: &[u8]) -> FileRef {
    let sha = sha(bytes);
    let hex = sha.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    });
    FileRef {
        iri: Reference::parse(&format!("urn:sha256:{hex}")).expect("fixed iri"),
        sha256: sha,
        media_type: MediaType("application/octet-stream".to_owned()),
    }
}

/// Which kind of answer a call gave, never the details: the error's variant or "answered".
fn variant<T>(r: &Result<T>) -> Option<std::mem::Discriminant<Error>> {
    r.as_ref().err().map(std::mem::discriminant)
}

/// A source that gives one chunk and then fails (a peer that dies half way).
struct FailsAfterOne {
    first: Option<Vec<u8>>,
}

#[async_trait]
impl ByteSource for FailsAfterOne {
    async fn next(&mut self, _max: usize) -> Result<Vec<u8>> {
        self.first
            .take()
            .ok_or_else(|| Error::BackendFailed("the source died".to_owned()))
    }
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
        // M3: what a stranger hears about a file that exists is what they hear about one that was never stored.
        let never = ref_of(format!("never stored: {path}").as_bytes());
        want(
            variant(&fx.fremd.open_by_ref(f, &Ctl::none()).await)
                == variant(&fx.fremd.open_by_ref(&never, &Ctl::none()).await),
            &format!(
                "{path}: a stranger can tell an existing reference from a missing one (open_by_ref)"
            ),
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
    stranger_hears_the_same(fx, facts.file_ref(), &bytes, &opts).await?;
    stays_out_of_the_walk(fx, &opts).await?;
    limits_leave_nothing(fx, &opts).await
}

/// M3: a stranger hears the same for bytes that exist elsewhere as for bytes that exist nowhere.
async fn stranger_hears_the_same(
    fx: &Fixture,
    file: &FileRef,
    bytes: &[u8],
    opts: &BlobOpts,
) -> Check {
    want(
        variant(&fx.fremd.stat_by_ref(file).await)
            == variant(
                &fx.fremd
                    .stat_by_ref(&ref_of(b"stored nowhere at all"))
                    .await,
            ),
        "store_blob: a stranger can tell a stored reference from a missing one (stat_by_ref)",
    )?;
    let elsewhere = fx
        .fremd
        .store_blob(&mut MemSource::from(bytes.to_vec()), opts, &Ctl::none())
        .await;
    let nowhere = fx
        .fremd
        .store_blob(
            &mut MemSource::from(b"stored nowhere at all".to_vec()),
            opts,
            &Ctl::none(),
        )
        .await;
    want(
        variant(&elsewhere) == variant(&nowhere),
        "store_blob: a stranger can tell bytes that exist elsewhere from new bytes",
    )?;
    Ok(())
}

/// M2: the stored blob never shows in the asker's walk or list (it lives in a hidden space, found only by reference).
async fn stays_out_of_the_walk(fx: &Fixture, opts: &BlobOpts) -> Check {
    let paths = |w: Vec<(String, crate::entry::Entry)>| {
        w.into_iter().map(|(p, e)| (p, e.id)).collect::<Vec<_>>()
    };
    let before = paths(walk(&*fx.anna).await?);
    let hidden = b"a blob that must stay out of every listing".to_vec();
    s(fx.anna
        .store_blob(&mut MemSource::from(hidden), opts, &Ctl::none())
        .await)?;
    want(
        paths(walk(&*fx.anna).await?) == before,
        "store_blob: the stored blob shows in the asker's walk or list",
    )?;
    Ok(())
}

/// M4 and M1: a limit, a declared size over it and a source that dies half way leave nothing behind.
async fn limits_leave_nothing(fx: &Fixture, opts: &BlobOpts) -> Check {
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
    // M4: a declared size over the limit is refused BEFORE the first read (this source fails when it is read at all).
    refused(
        fx.anna
            .store_blob(
                &mut FailsAfterOne { first: None },
                &small.clone().declaring(ByteCount::new(1 << 30)),
                &Ctl::none(),
            )
            .await,
        "a declared size over the limit",
        |e| matches!(e, Error::TooLarge),
    )?;
    // M1: a refused store and a source that fails after one chunk leave NOTHING behind (no file by reference, not even the first chunk).
    let over = b"far over the limit".to_vec();
    nothing_left(fx, &over, "a store over the limit").await?;
    let whole = b"a source that dies half way: the first chunk and the rest".to_vec();
    let (first, _) = whole.split_at(8);
    refused(
        fx.anna
            .store_blob(
                &mut FailsAfterOne {
                    first: Some(first.to_vec()),
                },
                opts,
                &Ctl::none(),
            )
            .await,
        "a source that fails after one chunk",
        |e| {
            matches!(
                e,
                Error::BackendFailed(_) | Error::Cancelled | Error::Timeout
            )
        },
    )?;
    nothing_left(fx, first, "a source that fails after one chunk").await?;
    nothing_left(fx, &whole, "a source that fails after one chunk (whole)").await?;
    Ok(())
}

/// `bytes` are not known by reference to the asker (the answer is `NotFound`).
async fn nothing_left(fx: &Fixture, bytes: &[u8], what: &str) -> Check {
    refused(
        fx.anna.stat_by_ref(&ref_of(bytes)).await,
        &format!("{what}: something was left behind"),
        |e| matches!(e, Error::NotFound(_)),
    )
}
