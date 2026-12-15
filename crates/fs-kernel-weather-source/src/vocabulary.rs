//! Which quantities a source speaks, and in which unit.
//!
//! Pattern: Registry - names to units, loaded from data by whoever builds the source.

use std::collections::BTreeMap;

use fs_kernel_types::UnitRef;

use crate::{Reading, WeatherQuantity};

/// Pattern: Registry - the quantities a source delivers, each with the ONE unit it delivers it in (a UCUM unit such as `Cel`,
/// `mm`, `m/s`, `%`, `hPa`, `deg`). The entries are data of the source's catalog entry; this type holds them and answers.
/// Showing another unit (degrees Fahrenheit) is a conversion of the units standard, never a second stored value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    entries: BTreeMap<WeatherQuantity, UnitRef>,
}

impl Vocabulary {
    /// A vocabulary with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same vocabulary with `quantity` delivered in `unit` (a second entry for a name replaces the first).
    #[must_use]
    pub fn with(mut self, quantity: WeatherQuantity, unit: UnitRef) -> Self {
        self.entries.insert(quantity, unit);
        self
    }

    /// The unit `quantity` is delivered in, if the vocabulary has it.
    #[must_use]
    pub fn unit_of(&self, quantity: &WeatherQuantity) -> Option<&UnitRef> {
        self.entries.get(quantity)
    }

    /// Whether `reading` is a quantity of this vocabulary in exactly its unit.
    #[must_use]
    pub fn admits(&self, reading: &Reading) -> bool {
        self.unit_of(reading.quantity())
            .is_some_and(|unit| unit == &reading.measure().unit)
    }

    /// Whether nothing is in it.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries, ordered by name.
    pub fn iter(&self) -> impl Iterator<Item = (&WeatherQuantity, &UnitRef)> {
        self.entries.iter()
    }
}
