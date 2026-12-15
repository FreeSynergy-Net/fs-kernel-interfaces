//! The list of rows.
//!
//! Pattern: Abstract Factory - a suite makes its rows; the frame never knows the standard.

use fs_kernel_types_conformance::{Rule, Suite, SuiteId};

use super::Fixture;
use super::answer_rows::{CellEcho, Fresh, InWindow, Named, Units};
use super::edge_rows::{BeyondHorizon, Deterministic, OutsideCoverage};

/// The rows W2 to W9, for every weather source.
#[derive(Clone, Copy, Debug)]
pub struct WeatherSourceSuite;

impl<F: Fixture> Suite<F> for WeatherSourceSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("weather-source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Named),
            Box::new(CellEcho),
            Box::new(Units),
            Box::new(InWindow),
            Box::new(Fresh),
            Box::new(Deterministic),
            Box::new(OutsideCoverage),
            Box::new(BeyondHorizon),
        ]
    }
}
