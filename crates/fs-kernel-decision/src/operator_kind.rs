//! The kind and the version of an operator.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - checked once, then read as written.

use std::borrow::Cow;
use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::name_form::dotted;

/// Pattern: Value Object - the stable name of one KIND of operator (`guard.actors`, `filter.format`): a dotted lower-case
/// word of at most [`DOTTED_NAME_MAX`](crate::DOTTED_NAME_MAX) bytes. A kind is code (a signed crate); an operator is an
/// object made from a kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperatorKind(Cow<'static, str>);

impl OperatorKind {
    /// The constant `word`, for `const` items: there a bad form does not compile.
    ///
    /// # Panics
    /// `word` does not have the form; in a `const` item that is a compile error.
    #[must_use]
    pub const fn fixed(word: &'static str) -> Self {
        assert!(dotted(word).is_ok(), "not a dotted lower-case word");
        Self(Cow::Borrowed(word))
    }
}

impl CheckedName for OperatorKind {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        dotted(text)?;
        Ok(Self(Cow::Owned(text.to_owned())))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for OperatorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the version of a kind of operator: three numbers, compared in order. A kind whose behaviour
/// changes gets a higher version; an object that names a kind names its version too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperatorVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

impl OperatorVersion {
    /// The version `major.minor.patch`.
    #[must_use]
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// The three numbers, in order.
    #[must_use]
    pub const fn parts(self) -> (u32, u32, u32) {
        (self.major, self.minor, self.patch)
    }
}

impl fmt::Display for OperatorVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_is_a_dotted_word_and_never_a_sentence() {
        assert!(OperatorKind::parse("guard.actors").is_ok());
        assert_eq!(OperatorKind::parse(""), Err(TypeProblem::Empty));
        assert!(OperatorKind::parse("Guard Actors").is_err());
        assert_eq!(
            OperatorKind::fixed("filter.format").to_string(),
            "filter.format"
        );
    }

    #[test]
    fn versions_compare_in_order() {
        assert!(OperatorVersion::new(0, 9, 0) < OperatorVersion::new(0, 10, 0));
        assert_eq!(OperatorVersion::new(1, 2, 3).to_string(), "1.2.3");
        assert_eq!(OperatorVersion::new(1, 2, 3).parts(), (1, 2, 3));
    }
}
