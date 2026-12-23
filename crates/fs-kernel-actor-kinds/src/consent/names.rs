//! The names of a run and of a step inside it.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - checked once, an object from there on.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest run or step name, in bytes.
const NAME_MAX: usize = 128;

/// Letters `a-z`, digits, and `-`, `.`, `_` inside; the first and the last character are a letter or a digit.
fn name_form(text: &str) -> bool {
    let edge = |c: Option<char>| c.is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    edge(text.chars().next())
        && edge(text.chars().next_back())
        && text
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_'))
}

fn checked(text: &str) -> Result<String, TypeProblem> {
    if text.is_empty() {
        Err(TypeProblem::Empty)
    } else if text.len() > NAME_MAX {
        Err(TypeProblem::TooLong)
    } else if !name_form(text) {
        Err(TypeProblem::Character)
    } else {
        Ok(text.to_owned())
    }
}

macro_rules! name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                checked(text).map(Self)
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name!(
    /// Pattern: Value Object - the name of one run of a workflow, as the door knows it (not an `ObjectRef`).
    RunName
);
name!(
    /// Pattern: Value Object - the name of one step inside a run (not an `ObjectRef`).
    StepName
);
