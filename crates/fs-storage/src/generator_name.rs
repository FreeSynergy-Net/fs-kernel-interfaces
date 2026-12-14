//! `GeneratorName`: the AS2 `generator` of an entry, checked once (parse, don't validate).
//!
//! Pattern: Value Object under a Layer Supertype (`fs_types::contract_name::CheckedName`) - a generator is a program or
//! module key (`capture`, `net.example.scanner`), no file name; the form is the one of a provider key, checked once at the
//! edge and an object from there on. Held here on the `CheckedName` rules (no `fs-types` release; decision of the 0.7.0 gate).

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use std::fmt;
use std::str::FromStr;

/// The longest generator name, in bytes.
pub const GENERATOR_NAME_MAX: usize = 128;

/// What made an entry (AS2 `generator`): 1 to [`GENERATOR_NAME_MAX`] bytes of ASCII letters, digits, `-`, `_`, `.`, the
/// first a letter. So the empty text, a path separator, a control character and a very long text can never be one. Case
/// counts. No `Default`: there is no empty generator (an entry without one holds `None`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GeneratorName(String);

impl GeneratorName {
    /// Check `text` once and keep it exactly as written.
    ///
    /// # Errors
    /// `Empty`, `TooLong` or `Character` (see [`CheckedName::parse`]).
    pub fn new(text: &str) -> Result<Self, TypeProblem> {
        <Self as CheckedName>::parse(text)
    }
}

impl CheckedName for GeneratorName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > GENERATOR_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
        if !first.is_ascii_alphabetic() || !text.bytes().all(inside) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for GeneratorName {
    type Err = TypeProblem;
    fn from_str(text: &str) -> Result<Self, TypeProblem> {
        Self::new(text)
    }
}

impl TryFrom<&str> for GeneratorName {
    type Error = TypeProblem;
    fn try_from(text: &str) -> Result<Self, TypeProblem> {
        Self::new(text)
    }
}

impl fmt::Display for GeneratorName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
