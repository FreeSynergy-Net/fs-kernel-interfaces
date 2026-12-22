//! The person of the session.
//!
//! Pattern: Value Object - who the session belongs to (the OS account); programs start as this person and never as root.

use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest account name, in bytes.
pub const SESSION_PERSON_MAX: usize = 128;

/// Pattern: Value Object - the OS account of the person whose session this is: 1 to 128 bytes, no control character, kept
/// as written.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionPerson(String);

impl CheckedName for SessionPerson {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > SESSION_PERSON_MAX {
            return Err(TypeProblem::TooLong);
        }
        if text.chars().any(char::is_control) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionPerson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
