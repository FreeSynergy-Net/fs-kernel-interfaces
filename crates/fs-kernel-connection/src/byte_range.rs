//! A byte range as a parameter of a source.
//!
//! Pattern: Value Object - a start and a length, checked against overflow; it becomes the HTTP `Range` of the request.

use fs_kernel_types::TypeProblem;

/// Pattern: Value Object - the bytes `start` to `start + len` (exclusive) of the answer: `len` above zero, and the end does not
/// overflow. The request header is built from this value only ([`ByteRange::http_header_value`]), never from text a caller fills.
/// Whether `len` fits the entry's size cap is checked by the fetch, before any byte is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ByteRange {
    start: u64,
    len: u64,
}

impl ByteRange {
    /// The range of `len` bytes from `start`.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`] for a length of zero, [`TypeProblem::TooLong`] when `start + len` overflows.
    pub fn new(start: u64, len: u64) -> Result<Self, TypeProblem> {
        if len == 0 {
            return Err(TypeProblem::Empty);
        }
        if start.checked_add(len).is_none() {
            return Err(TypeProblem::TooLong);
        }
        Ok(Self { start, len })
    }

    /// The first byte.
    #[must_use]
    pub fn start(self) -> u64 {
        self.start
    }

    /// The number of bytes asked.
    #[must_use]
    pub fn length(self) -> u64 {
        self.len
    }

    /// The last byte asked (inclusive), as HTTP counts it.
    #[must_use]
    pub fn last(self) -> u64 {
        self.start + self.len - 1
    }

    /// The value of the `Range` request header: `bytes=start-last`.
    #[must_use]
    pub fn http_header_value(self) -> String {
        format!("bytes={}-{}", self.start, self.last())
    }

    /// The text that names this range in a cache key.
    pub(crate) fn key(self) -> String {
        format!("range:{}+{}", self.start, self.len)
    }
}
