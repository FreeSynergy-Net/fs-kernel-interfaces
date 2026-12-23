//! The sha256 of the fake: the `FileRef` of some bytes. The fake's revision of a file is the same digest as lower-case hex
//! (its own choice; the contract only says the revision is opaque and changes with the content).
//!
//! Pattern: Value helper (pure functions).

use crate::revision::Revision;
use fs_kernel_types::{BasicValue, FileRef, MediaType, Reference};
use sha2::{Digest, Sha256};
use std::fmt::Write;

/// A sha256 as lower-case hex.
pub(super) fn hex(sha: &[u8; 32]) -> String {
    sha.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// The revision the fake gives a file: the sha256 of its content as lower-case hex (the fake's own choice).
pub(super) fn revision_of(sha: &[u8; 32]) -> Revision {
    Revision::new(&hex(sha)).expect("64 hex characters are a revision")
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
