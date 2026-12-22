//! What the source said about how long its answer holds.
//!
//! Pattern: Value Object - the `Expires` instant and the optional `ETag`.

use fs_kernel_types::Utc;

use crate::Etag;

/// Pattern: Value Object - the cache facts of an answer: it holds until `expires` (never fetched again earlier), and may carry the
/// source's entity tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheFacts {
    expires: Utc,
    etag: Option<Etag>,
}

impl CacheFacts {
    /// Facts of an answer that holds until `expires`.
    #[must_use]
    pub fn until(expires: Utc, etag: Option<Etag>) -> Self {
        Self { expires, etag }
    }

    /// The instant before which the entry is not asked again.
    #[must_use]
    pub fn expires(&self) -> Utc {
        self.expires
    }

    /// The entity tag, if the source gave one.
    #[must_use]
    pub fn etag(&self) -> Option<&Etag> {
        self.etag.as_ref()
    }

    /// Whether the answer still holds at `now`.
    #[must_use]
    pub fn holds_at(&self, now: Utc) -> bool {
        now < self.expires
    }
}
