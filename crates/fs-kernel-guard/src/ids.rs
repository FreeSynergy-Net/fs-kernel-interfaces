//! The two names of this contract.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - parse, don't validate: built once, at the door.

use std::fmt;

use fs_kernel_types::{CheckedName, TypeProblem};

/// The longest participant name, in bytes.
const PARTICIPANT_MAX: usize = 64;
/// The longest call id, in bytes.
const CALL_ID_MAX: usize = 128;

/// Lower-case ASCII letters, digits and the given separators; first and last a letter or digit; no doubled separator.
pub(crate) fn plain(text: &str, max: usize, separators: &[u8]) -> Result<(), TypeProblem> {
    let (Some(first), Some(last)) = (text.bytes().next(), text.bytes().next_back()) else {
        return Err(TypeProblem::Empty);
    };
    if text.len() > max {
        return Err(TypeProblem::TooLong);
    }
    let word = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let formed = word(first)
        && word(last)
        && text.bytes().all(|b| word(b) || separators.contains(&b))
        && !text
            .as_bytes()
            .windows(2)
            .any(|w| !word(w[0]) && !word(w[1]));
    if formed {
        Ok(())
    } else {
        Err(TypeProblem::Character)
    }
}

/// Pattern: Value Object - the AI or bot an invitation and a release are about, as the door knows it: 1 to 64 bytes of
/// lower-case ASCII letters, digits, `-`, `_` and `.`. It comes from a fact of the door (a seat), never from what a caller
/// says about itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParticipantName(String);

impl ParticipantName {
    /// A name from the spelling a person or a seat gave: trimmed and lower-cased, then [`parse`](CheckedName::parse)d. `Claude-1 `
    /// and `claude-1` are the same participant.
    ///
    /// # Errors
    /// As [`parse`](CheckedName::parse), on the folded text.
    pub fn from_spelling(text: &str) -> Result<Self, TypeProblem> {
        Self::parse(&text.trim().to_lowercase())
    }
}

impl CheckedName for ParticipantName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        plain(text, PARTICIPANT_MAX, b"-_.")?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ParticipantName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the id of ONE call the engine issued: 1 to 128 bytes of lower-case ASCII letters, digits, `-`
/// and `_`. The question about it is module state, found by this id.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallId(String);

impl CheckedName for CallId {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        plain(text, CALL_ID_MAX, b"-_")?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CallId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
