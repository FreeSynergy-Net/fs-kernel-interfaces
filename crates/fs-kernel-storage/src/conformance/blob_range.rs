//! The ranged read by reference (`blob.by-ref.range`): what a picture view needs to read a window of a stored blob.
//!
//! Pattern: Rule helper.

use super::blob_life::{BlobFixture, stored};
use super::fixture::{Check, read_range, s, want};
use crate::ctl::Ctl;

/// `blob.by-ref.range`: after `open_by_ref`, `Blob::read(offset, length)` returns exactly that range; a read at the end or behind it is empty.
pub(super) async fn by_ref_range(fx: &BlobFixture) -> Check {
    let bytes: Vec<u8> = (0..10_000_u32).map(|i| (i % 251) as u8).collect();
    let Some(f) = stored(&*fx.mine, &bytes).await? else {
        return Ok(());
    };
    let blob = s(fx.mine.open_by_ref(&f, &Ctl::none()).await)?;
    let size = bytes.len() as u64;
    want(
        read_range(&*blob, size, 100, 50).await? == bytes[100..150],
        "open_by_ref: a ranged read does not return exactly the range",
    )?;
    want(
        read_range(&*blob, size, size - 10, 100).await? == bytes[bytes.len() - 10..],
        "open_by_ref: a read over the end does not stop at the end",
    )?;
    want(
        s(blob.read(size, 10).await)?.is_empty() && s(blob.read(size + 500, 10).await)?.is_empty(),
        "open_by_ref: a read at or behind the end is not empty",
    )
}
