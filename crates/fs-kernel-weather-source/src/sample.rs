//! The weather at one instant.
//!
//! Pattern: Value Object - valid on construction: every quantity at most once, never empty.

use fs_kernel_types::Utc;

use crate::{ForecastProblem, Reading, WeatherCode, WeatherQuantity};
use fs_kernel_types::Measure;

/// Pattern: Value Object - the readings and the optional condition code at one instant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    at: Utc,
    readings: Vec<Reading>,
    code: Option<WeatherCode>,
}

impl Sample {
    /// A sample at `at`.
    ///
    /// # Errors
    /// `EmptySample` (no reading and no code), `DuplicateQuantity`.
    pub fn new(
        at: Utc,
        readings: Vec<Reading>,
        code: Option<WeatherCode>,
    ) -> Result<Self, ForecastProblem> {
        if readings.is_empty() && code.is_none() {
            return Err(ForecastProblem::EmptySample);
        }
        let twice = readings
            .iter()
            .enumerate()
            .any(|(i, r)| readings[..i].iter().any(|o| o.quantity() == r.quantity()));
        if twice {
            return Err(ForecastProblem::DuplicateQuantity);
        }
        Ok(Self { at, readings, code })
    }

    /// The instant.
    #[must_use]
    pub fn at(&self) -> Utc {
        self.at
    }

    /// The readings, in the order given.
    #[must_use]
    pub fn readings(&self) -> &[Reading] {
        &self.readings
    }

    /// The condition code, if the source gave one.
    #[must_use]
    pub fn code(&self) -> Option<WeatherCode> {
        self.code
    }

    /// The amount of `quantity`, if this sample has it.
    #[must_use]
    pub fn measure_of(&self, quantity: &WeatherQuantity) -> Option<&Measure> {
        self.readings
            .iter()
            .find(|r| r.quantity() == quantity)
            .map(Reading::measure)
    }
}
