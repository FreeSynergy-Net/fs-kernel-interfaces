//! What a fetch brings back.
//!
//! Pattern: Value Object - bounded bytes and the facts that belong to them.

use fs_kernel_types::MediaTypeName;

use crate::{AttributionRef, ByteCap, CacheFacts, FetchRefusal, Served};

/// Pattern: Value Object - the answer of a fetch: bytes that never exceed the cap they were made under, their media type, the cache
/// facts, the attribution of the entry and where it was served from. The parser sees these bytes only; there is no unbounded form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    bytes: Vec<u8>,
    media: MediaTypeName,
    cache: CacheFacts,
    attribution: AttributionRef,
    served: Served,
}

impl Fetched {
    /// An answer of `bytes`, made under `cap`.
    ///
    /// # Errors
    /// [`FetchRefusal::TooBig`] when the bytes are more than the cap: no `Fetched` exists for them.
    pub fn new(
        bytes: Vec<u8>,
        cap: ByteCap,
        media: MediaTypeName,
        cache: CacheFacts,
        attribution: AttributionRef,
        served: Served,
    ) -> Result<Self, FetchRefusal> {
        if bytes.len() > cap.bytes() {
            return Err(FetchRefusal::TooBig);
        }
        Ok(Self {
            bytes,
            media,
            cache,
            attribution,
            served,
        })
    }

    /// The same answer, served another way (from the cache, or offline).
    #[must_use]
    pub fn served_as(mut self, served: Served) -> Self {
        self.served = served;
        self
    }

    /// The bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The media type the source gave.
    #[must_use]
    pub fn media(&self) -> &MediaTypeName {
        &self.media
    }

    /// The cache facts (`Expires`, `ETag`).
    #[must_use]
    pub fn cache(&self) -> &CacheFacts {
        &self.cache
    }

    /// The name of the attribution of the entry.
    #[must_use]
    pub fn attribution(&self) -> &AttributionRef {
        &self.attribution
    }

    /// Where this answer came from, with its age when it is not fresh.
    #[must_use]
    pub fn served(&self) -> Served {
        self.served
    }
}
