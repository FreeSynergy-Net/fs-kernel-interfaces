//! One measured or forecast value.
//!
//! Pattern: Value Object - a quantity and its amount with a unit.

use fs_kernel_types::Measure;

use crate::WeatherQuantity;

/// Pattern: Value Object - what is measured ([`WeatherQuantity`]) and how much ([`Measure`], a decimal with a UCUM unit).
/// No float, no bare number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    quantity: WeatherQuantity,
    measure: Measure,
}

impl Reading {
    /// A reading of `quantity`.
    #[must_use]
    pub fn new(quantity: WeatherQuantity, measure: Measure) -> Self {
        Self { quantity, measure }
    }

    /// What is measured.
    #[must_use]
    pub fn quantity(&self) -> &WeatherQuantity {
        &self.quantity
    }

    /// How much, with its unit.
    #[must_use]
    pub fn measure(&self) -> &Measure {
        &self.measure
    }
}
