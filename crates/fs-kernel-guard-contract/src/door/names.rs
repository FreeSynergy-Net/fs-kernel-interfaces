//! The two names of the door that are not kernel names.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - parse, don't validate.

use std::fmt;

use fs_kernel_types::{CheckedName, TypeProblem};

use crate::ids::plain;

/// The longest instance or group name, in bytes.
const NAME_MAX: usize = 64;

macro_rules! plain_name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                plain(text, NAME_MAX, b"-_.")?;
                Ok(Self(text.to_owned()))
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

plain_name!(
    /// Pattern: Value Object - the id of ONE operator (an object made from a kind): 1 to 64 bytes of lower-case ASCII
    /// letters, digits, `-`, `_` and `.`.
    InstanceName
);
plain_name!(
    /// Pattern: Value Object - the name of a group a positive base is about (`Member of X`): same form as [`InstanceName`].
    GroupName
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_checked_once() {
        assert!(InstanceName::parse("actors-1").is_ok());
        assert_eq!(GroupName::parse(""), Err(TypeProblem::Empty));
        assert!(GroupName::parse("Group X").is_err());
        assert_eq!(
            InstanceName::parse(&"a".repeat(65)),
            Err(TypeProblem::TooLong)
        );
    }
}
