//! The bytes a caller serves WITH a command, pulled by the service (`FormSource.invokeWithBlob`).
//!
//! Pattern: Port (pull, the caller serves, the service reads in chunks) - the Rust side of `Common.Blob`. The source is a possibly
//! hostile peer: the service asks `size` BEFORE the first byte, counts what it reads, ends at its own total and per-read time limits and
//! refuses a source that answers more than it declared. A source that fails part-way leaves nothing behind (the module removes its
//! staging). Nothing is used before the last chunk has been verified.

use fs_kernel_formats::MediaType;

use super::Refusal;

/// What a source says about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PulledSize {
    /// How many bytes it will deliver (checked against the limit before the first read, counted while reading).
    pub bytes: u64,
    /// The media type the CALLER says, parsed once at the edge (`None` when the claim does not parse). Foreign data: the service
    /// measures the real type from the bytes and never trusts this one.
    pub claimed_media_type: Option<MediaType>,
}

impl PulledSize {
    /// A size of `bytes` with the type the caller claims (text from the wire: parsed here, once; an unparsable claim is no claim).
    #[must_use]
    pub fn new(bytes: u64, claimed_media_type: &str) -> Self {
        Self {
            bytes,
            claimed_media_type: MediaType::new(claimed_media_type),
        }
    }
}

/// Pattern: Port - the bytes behind a command, read by range. A read may answer FEWER bytes than asked; empty = the end.
#[allow(async_fn_in_trait)]
pub trait PulledBlob {
    /// Size and claimed type.
    ///
    /// # Errors
    /// [`Refusal`] when the source cannot say.
    async fn size(&self) -> Result<PulledSize, Refusal>;

    /// Up to `length` bytes from `offset`.
    ///
    /// # Errors
    /// [`Refusal`] when the source fails.
    async fn read(&self, offset: u64, length: u32) -> Result<Vec<u8>, Refusal>;
}
