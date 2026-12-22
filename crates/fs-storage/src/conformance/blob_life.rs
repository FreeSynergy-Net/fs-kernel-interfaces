//! The rules of `BlobLifecycle::delete_blob`: the end of a blob's life, for the asker's own copy only.
//!
//! Pattern: Rule set (one function per rule, `Ok` or the reason) with Template method (`run_blob_lifecycle`).

use super::blob_range;
use super::fixture::{Check, record, s, sha, want};
use crate::blob_life::{BlobDrop, BlobLifecycle};
use crate::blob_store::BlobOpts;
use crate::ctl::{Ctl, MemSource};
use crate::error::{Error, Result};
use crate::facts::ByteCount;
use fs_kernel_fixture_kit::Report;
use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use std::fmt::Write;
use std::time::Duration;

/// Three handles on one blob root: the asker, another owner on the same root, and a provider that does not override `delete_blob`.
pub struct BlobFixture {
    /// The asker: stores and deletes its own blobs.
    pub mine: Box<dyn BlobLifecycle>,
    /// Another owner on the same root (never stored what the asker stored, unless a rule says so).
    pub other: Box<dyn BlobLifecycle>,
    /// A provider that keeps the default `delete_blob`.
    pub plain: Box<dyn BlobLifecycle>,
}

fn opts() -> BlobOpts {
    BlobOpts::new(
        ByteCount::new(1 << 20),
        Duration::from_secs(5),
        Duration::from_secs(30),
    )
}

/// A reference to bytes that nobody stored.
fn unknown(seed: &str) -> FileRef {
    let sha = sha(seed.as_bytes());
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

/// Store `bytes` for `p`; `None` when the provider does not store by content (the rules then cannot be verified).
pub(super) async fn stored(
    p: &dyn BlobLifecycle,
    bytes: &[u8],
) -> std::result::Result<Option<FileRef>, String> {
    match p
        .store_blob(&mut MemSource::from(bytes.to_vec()), &opts(), &Ctl::none())
        .await
    {
        Err(Error::Unsupported { .. }) => Ok(None),
        other => Ok(Some(s(other)?.file_ref().clone())),
    }
}

fn not_found<T>(r: &Result<T>) -> bool {
    matches!(r, Err(Error::NotFound(_)))
}

/// `blob.delete.gone`: after the delete, `stat_by_ref` and `open_by_ref` answer `NotFound` for the asker.
async fn gone(fx: &BlobFixture) -> Check {
    let Some(f) = stored(&*fx.mine, b"a blob that is dropped").await? else {
        return Ok(());
    };
    match fx.mine.delete_blob(&f, &Ctl::none()).await {
        Err(Error::Unsupported { .. }) => return Ok(()),
        other => want(
            s(other)? == BlobDrop::Dropped,
            "delete_blob of an own blob did not answer Dropped",
        )?,
    }
    want(
        not_found(&fx.mine.stat_by_ref(&f).await),
        "stat_by_ref still answers after delete_blob",
    )?;
    want(
        not_found(&fx.mine.open_by_ref(&f, &Ctl::none()).await),
        "open_by_ref still answers after delete_blob",
    )
}

/// `blob.delete.twice`: the second delete answers exactly like a reference nobody stored (`NotFound`), no other error.
async fn twice(fx: &BlobFixture) -> Check {
    let Some(f) = stored(&*fx.mine, b"a blob that is dropped twice").await? else {
        return Ok(());
    };
    if let Err(Error::Unsupported { .. }) = fx.mine.delete_blob(&f, &Ctl::none()).await {
        return Ok(());
    }
    let second = fx.mine.delete_blob(&f, &Ctl::none()).await;
    let never = fx
        .mine
        .delete_blob(&unknown("never stored"), &Ctl::none())
        .await;
    want(
        not_found(&second) && not_found(&never),
        "the second delete_blob does not answer like an unknown reference (NotFound)",
    )
}

/// `blob.delete.foreign-is-unknown`: a reference that exists only for someone else answers exactly like one nobody stored (`NotFound`,
/// never `Forbidden`), and the owner's blob is still there.
async fn foreign_is_unknown(fx: &BlobFixture) -> Check {
    let Some(f) = stored(&*fx.mine, b"a blob of somebody else").await? else {
        return Ok(());
    };
    let foreign = fx.other.delete_blob(&f, &Ctl::none()).await;
    if let Err(Error::Unsupported { .. }) = foreign {
        return Ok(());
    }
    let never = fx
        .other
        .delete_blob(&unknown("stored nowhere"), &Ctl::none())
        .await;
    want(
        not_found(&foreign) && not_found(&never),
        "delete_blob of a foreign reference does not answer like an unknown one (NotFound)",
    )?;
    want(
        s(fx.mine.stat_by_ref(&f).await).is_ok(),
        "a foreign delete_blob removed the owner's blob",
    )
}

/// `blob.delete.other-copy-survives`: another owner holds the same bytes; my delete leaves their copy (never dedup across owners).
async fn other_copy_survives(fx: &BlobFixture) -> Check {
    let bytes = b"the same bytes in two owners' hands";
    let (Some(mine), Some(theirs)) = (
        stored(&*fx.mine, bytes).await?,
        stored(&*fx.other, bytes).await?,
    ) else {
        return Ok(());
    };
    if let Err(Error::Unsupported { .. }) = fx.mine.delete_blob(&mine, &Ctl::none()).await {
        return Ok(());
    }
    want(
        not_found(&fx.mine.stat_by_ref(&mine).await),
        "my copy is still there after delete_blob",
    )?;
    want(
        s(fx.other.stat_by_ref(&theirs).await).is_ok(),
        "delete_blob removed another owner's copy of the same bytes",
    )?;
    let blob = s(fx.other.open_by_ref(&theirs, &Ctl::none()).await)?;
    want(
        s(blob.read(0, bytes.len() as u64).await)? == bytes,
        "the other owner's bytes changed after my delete_blob",
    )
}

/// `blob.delete.default-unsupported`: a provider that does not override stays `Unsupported` (the Null Object), and nothing is removed.
async fn default_unsupported(fx: &BlobFixture) -> Check {
    let f = unknown("default answer");
    match fx.plain.delete_blob(&f, &Ctl::none()).await {
        Err(Error::Unsupported { .. }) => Ok(()),
        other => Err(format!(
            "a provider that does not override delete_blob answered {other:?}"
        )),
    }
}

/// Run every rule of the blob lifecycle (and the ranged read by reference), each on a fresh fixture.
pub async fn run_blob_lifecycle(make: &dyn Fn() -> BlobFixture) -> Report {
    let mut r = Report::default();
    record(&mut r, "blob.delete.gone", gone(&make()).await);
    record(&mut r, "blob.delete.twice", twice(&make()).await);
    record(
        &mut r,
        "blob.delete.foreign-is-unknown",
        foreign_is_unknown(&make()).await,
    );
    record(
        &mut r,
        "blob.delete.other-copy-survives",
        other_copy_survives(&make()).await,
    );
    record(
        &mut r,
        "blob.delete.default-unsupported",
        default_unsupported(&make()).await,
    );
    record(
        &mut r,
        "blob.by-ref.range",
        blob_range::by_ref_range(&make()).await,
    );
    r
}
