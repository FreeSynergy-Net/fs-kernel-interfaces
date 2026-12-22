//! What the fake recorded about an entry and its pages.
//!
//! Pattern: Value Object - read-only facts the fake answers from.

use std::time::Duration;

use fs_kernel_types::MediaTypeName;

use crate::{Etag, SourceSheet};

/// One recorded entry: its sheet and where it starts.
#[derive(Clone, Debug)]
pub(super) struct RecordedEntry {
    pub sheet: SourceSheet,
    pub start: String,
}

/// What a recorded address does.
#[derive(Clone, Debug)]
pub(super) enum Reply {
    /// Redirects to another address.
    Redirect(String),
    /// Answers bytes.
    Answer(Answer),
}

/// How the recorded server treats a `Range` request (a closed set of test behaviours).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RangeBehaviour {
    /// Answers exactly the bytes asked, with a matching `Content-Range`.
    Honour,
    /// Ignores `Range` and answers the whole body.
    Ignore,
    /// Answers one byte too few.
    Short,
    /// Answers the right bytes with a `Content-Range` that starts one byte off.
    Mismatch,
}

/// A recorded answer.
#[derive(Clone, Debug)]
pub(super) struct Answer {
    pub body: Vec<u8>,
    pub media: MediaTypeName,
    pub expires: Duration,
    pub etag: Option<Etag>,
    pub took: Duration,
    pub range: RangeBehaviour,
}
