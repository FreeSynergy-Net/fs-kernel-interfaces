//! The name of the credit a fetched answer carries.
//!
//! Pattern: Value Object - the NAME of a text object (all languages inside it), never the credit text.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, ProviderName};

/// Pattern: Value Object - the name of the attribution text object of an entry (`attribution.met-norway`). The licence and the
/// credit line live in that object; the answer only carries its name, so the program shows it and cannot forget it.
/// (Not `fs-kernel-weather-source::Attribution`: that would make every connection depend on the weather standard.)
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AttributionRef(ProviderName);

impl AttributionRef {
    /// The attribution named `name`.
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
