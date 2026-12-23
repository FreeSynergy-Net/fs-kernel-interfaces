//! What a provider is told when it stores bytes by content (`StorageProvider::store_blob`).
//!
//! Pattern: Parameter Object (the limits are DATA the module hands in from its settings; the provider enforces them, and keeps its own
//! code ceilings that no caller may raise) + Value Object (`ImageSize`, a picture's width and height measured from its header).

use std::time::Duration;

use fs_kernel_types::MediaType;

use crate::facts::ByteCount;

/// The width and height of a picture, measured from the header of its bytes (never decoded, never said by a caller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageSize {
    width: u32,
    height: u32,
}

impl ImageSize {
    /// A size; `None` for a width or height of zero (that is no picture size).
    #[must_use]
    pub fn new(width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self { width, height })
    }

    /// Pixels across.
    #[must_use]
    pub fn width(self) -> u32 {
        self.width
    }

    /// Pixels down.
    #[must_use]
    pub fn height(self) -> u32 {
        self.height
    }
}

/// The limits and the claim of one `store_blob`. The source is a possibly hostile peer: the provider counts what it reads, refuses more
/// than `max_bytes` and more than `declared`, ends at the per-read and the total time limits, and keeps nothing on a failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlobOpts {
    /// The most bytes one blob may have (data of the module; the provider has a ceiling above it).
    pub max_bytes: ByteCount,
    /// How long ONE read of the source may take.
    pub per_read: Duration,
    /// How long the whole store may take.
    pub total: Duration,
    /// The size the CALLER says the source will deliver, if it says one (foreign data, never trusted): over `max_bytes` the provider
    /// refuses with `TooLarge` BEFORE the first read; the provider still counts what arrives and refuses a source that delivers more
    /// than it declared.
    pub declared: Option<ByteCount>,
    /// The media type the CALLER says (foreign data: the provider measures the real one from the bytes and never trusts this).
    pub claimed: Option<MediaType>,
}

impl BlobOpts {
    /// The limits; no claim.
    #[must_use]
    pub fn new(max_bytes: ByteCount, per_read: Duration, total: Duration) -> Self {
        Self {
            max_bytes,
            per_read,
            total,
            declared: None,
            claimed: None,
        }
    }

    /// With the size the caller says the source will deliver.
    #[must_use]
    pub fn declaring(mut self, declared: ByteCount) -> Self {
        self.declared = Some(declared);
        self
    }

    /// With the media type the caller claims.
    #[must_use]
    pub fn claiming(mut self, claimed: MediaType) -> Self {
        self.claimed = Some(claimed);
        self
    }
}
