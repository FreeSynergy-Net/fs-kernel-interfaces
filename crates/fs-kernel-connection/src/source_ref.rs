//! The name of a source entry.
//!
//! Pattern: Value Object - a checked name, as every name of a contract (a kind of `CheckedName`).

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, ProviderName};

/// Pattern: Value Object - the name of one source entry (`net.met.locationforecast`). It names an entry of the catalog; it is
/// never an address, so a caller cannot make the fetch go anywhere the entry does not.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceRef(ProviderName);

impl SourceRef {
    /// The entry named `name`.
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
