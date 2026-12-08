//! The name of a kind of object.
//!
//! Pattern: Value Object - the name of a kind, checked once. It is what the link routes by and what rights are asked about.
//! It is the name of the `fs_types::TypeDescription` (`Person`; `object` in `commands.json`), NOT the first part of a command key
//! (`person` of `person.update`): that one belongs to the command key.

use fs_types::TypeProblem;

use super::CheckedName;

/// The longest name of a kind, in bytes.
pub const KIND_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a kind (`Person`, `Task`): 1 to [`KIND_NAME_MAX`] bytes of ASCII letters, digits, `-`, `_`,
/// `.`, the first a letter. Case counts. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindName {
    name: String,
}

impl CheckedName for KindName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let _ = text;
        todo!("0.7.0 package 1")
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for KindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
