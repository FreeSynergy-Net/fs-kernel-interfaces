//! A reference to a credential, which a source entry must not have.
//!
//! Pattern: Value Object - the name of a vault entry; the secret never passes this crate.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, ProviderName};

/// Pattern: Value Object - the name of a vault entry (a credential lease). A source entry holds none: a sheet that names one is
/// refused ([`crate::FetchRefusal::NoCredentialAllowed`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseRef(ProviderName);

impl LeaseRef {
    /// The lease named `name`.
    ///
    /// # Errors
    /// [`TypeProblem`]: empty, too long, or a character a name does not hold.
    pub fn parse(name: &str) -> Result<Self, TypeProblem> {
        ProviderName::parse(name).map(Self)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
