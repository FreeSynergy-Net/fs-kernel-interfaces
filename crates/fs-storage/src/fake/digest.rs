//! The sha256 of the fake: the `FileRef` of some bytes and the revision of a file (the same digest as lower-case hex).
//!
//! Pattern: Value helper (pure functions).

use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use sha2::{Digest, Sha256};
use std::fmt::Write;

/// A sha256 as lower-case hex (the revision of a file, `Entry::etag`).
pub(super) fn hex(sha: &[u8; 32]) -> String {
    sha.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// A `FileRef` for `bytes`: the reference is the checksum (`urn:sha256:<hex>`), as in the v5 `FileStore`.
pub(super) fn make_ref(bytes: &[u8], media: &str) -> FileRef {
    let sha: [u8; 32] = Sha256::digest(bytes).into();
    let hex = hex(&sha);
    FileRef {
        iri: Reference::parse(&format!("urn:sha256:{hex}")).expect("fixed iri"),
        sha256: sha,
        media_type: MediaType(media.to_owned()),
    }
}
