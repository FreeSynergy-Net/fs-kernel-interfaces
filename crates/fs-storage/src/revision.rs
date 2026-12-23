//! `Revision`: the opaque marker of the content of one file (parse, don't validate).
//!
//! Pattern: Value object with a Guard in its only constructor (a revision that exists is not empty and not longer than
//! `MAX_REVISION_BYTES`; a provider never has to check it again).

use crate::error::{Error, Result, RevisionProblem};
use std::fmt;

/// Longest revision in bytes. Real etags are short (a hash as hex is 64 bytes); the cap keeps a hostile or broken
/// provider string from growing without bound.
pub const MAX_REVISION_BYTES: usize = 256;

/// The revision of a file: an opaque string of the provider that changes with every change of the content. The caller
/// never reads a meaning into it (not a hash, not a counter, not an order) and only hands it back as the `expect` of
/// `replace`. The same bytes written again MAY give the same revision or a new one; that is the provider's choice.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Revision(String);

impl Revision {
    /// Check `text` once and keep it.
    ///
    /// # Errors
    /// `Error::InvalidRevision` with the reason: empty, or more than [`MAX_REVISION_BYTES`] bytes.
    pub fn new(text: &str) -> Result<Self> {
        let reason = if text.is_empty() {
            RevisionProblem::Empty
        } else if text.len() > MAX_REVISION_BYTES {
            RevisionProblem::TooLong
        } else {
            return Ok(Self(text.to_owned()));
        };
        Err(Error::InvalidRevision { reason })
    }

    /// The revision as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Revision {
    type Error = Error;
    fn try_from(text: &str) -> Result<Self> {
        Self::new(text)
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
