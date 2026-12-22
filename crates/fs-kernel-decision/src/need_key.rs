//! The word of a thing waited for.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - checked once, then read as written.

use std::borrow::Cow;
use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::name_form::dotted;

/// Pattern: Value Object - what a not-yet waits for, as a word (`ballots.closed`): a dotted lower-case word of at most
/// [`DOTTED_NAME_MAX`](crate::DOTTED_NAME_MAX) bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NeedKey(Cow<'static, str>);

impl NeedKey {
    /// The constant `word`, for `const` items: there a bad form does not compile. Text that arrives at run time goes
    /// through [`CheckedName::parse`].
    ///
    /// # Panics
    /// `word` does not have the form; in a `const` item that is a compile error.
    #[must_use]
    pub const fn fixed(word: &'static str) -> Self {
        assert!(dotted(word).is_ok(), "not a dotted lower-case word");
        Self(Cow::Borrowed(word))
    }
}

impl CheckedName for NeedKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        dotted(text)?;
        Ok(Self(Cow::Owned(text.to_owned())))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NeedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
