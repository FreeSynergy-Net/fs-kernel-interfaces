//! `GeneratorName`: the AS2 `generator` of an entry, checked once (parse, don't validate).
//!
//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::contract_name::CheckedName`), extending `ProviderName` - a
//! generator is a program or module key (`capture`, `net.example.scanner`), no file name, so it IS a kind of provider key and
//! delegates every rule to it; only the meaning differs (what made an entry). No rule is copied here.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, ProviderName};
use std::fmt;
use std::str::FromStr;

/// What made an entry (AS2 `generator`): a [`ProviderName`] (1 to `PROVIDER_NAME_MAX` bytes of ASCII letters, digits, `-`,
/// `_`, `.`, the first a letter), so the empty text, a separator, a control character and over-long text can never be one.
/// Case counts. No `Default`: an entry without a generator holds `None`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GeneratorName(ProviderName);

impl GeneratorName {
    /// Check `text` once and keep it exactly as written.
    ///
    /// # Errors
    /// `Empty`, `TooLong` or `Character`, as [`ProviderName::parse`] answers.
    pub fn new(text: &str) -> Result<Self, TypeProblem> {
        <Self as CheckedName>::parse(text)
    }
}

impl CheckedName for GeneratorName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        ProviderName::parse(text).map(Self)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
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
        fmt::Display::fmt(&self.0, f)
    }
}
