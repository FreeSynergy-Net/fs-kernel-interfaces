//! The name of a thing the weather measures.
//!
//! Pattern: Value Object under the Layer Supertype `CheckedName` - checked once, then read as written; the list of valid
//! names is data (a [`crate::Vocabulary`]), never an enum.

use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest name of a quantity, in bytes.
pub const WEATHER_QUANTITY_MAX: usize = 128;

/// Pattern: Value Object - a CF standard name such as `air_temperature`: 1 to [`WEATHER_QUANTITY_MAX`] bytes of lower-case ASCII
/// letters, digits and `_`, the first a letter, no `_` at the end and no `__`. Case counts. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WeatherQuantity {
    name: String,
}

impl CheckedName for WeatherQuantity {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > WEATHER_QUANTITY_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
        if !first.is_ascii_lowercase()
            || !text.bytes().all(inside)
            || text.ends_with('_')
            || text.contains("__")
        {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for WeatherQuantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}
