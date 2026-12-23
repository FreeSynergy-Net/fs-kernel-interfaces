//! `EntryName`: one checked file or folder name (parse, don't validate).
//!
//! Pattern: Value object with a Guard in its only constructor (a name that exists has passed the rules of
//! `validate_name`; a provider never has to check it again).

use crate::error::Result;
use crate::ids::validate_name;
use std::fmt;

/// One file or folder name: not empty, at most 255 bytes, no `.` / `..`, no separator, no control or bidi
/// characters, not the reserved name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryName(String);

impl EntryName {
    /// Check `name` once and keep it.
    ///
    /// # Errors
    /// `Error::InvalidName` with the reason (see [`validate_name`]).
    pub fn new(name: &str) -> Result<Self> {
        validate_name(name)?;
        Ok(Self(name.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for EntryName {
    type Error = crate::error::Error;
    fn try_from(name: &str) -> Result<Self> {
        Self::new(name)
    }
}

impl fmt::Display for EntryName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
