//! The entity tag of an answer.
//!
//! Pattern: Value Object - a short printable text, checked once.

use fs_kernel_types::TypeProblem;

/// The longest tag, in bytes.
pub const ETAG_MAX: usize = 128;

/// Pattern: Value Object - the `ETag` a source gave: 1 to [`ETAG_MAX`] printable ASCII characters (quotes allowed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Etag(String);

impl Etag {
    /// The tag `text`.
    ///
    /// # Errors
    /// [`TypeProblem`]: empty, too long, or a character that is not printable ASCII.
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > ETAG_MAX {
            return Err(TypeProblem::TooLong);
        }
        if !text.bytes().all(|b| (0x20..0x7f).contains(&b)) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The tag as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
