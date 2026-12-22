//! The list of rows.
//!
//! Pattern: Abstract Factory - a suite makes its rows; the frame never knows the standard.

use fs_kernel_types_conformance::{Rule, Suite, SuiteId};

use super::Fixture;
use super::export_duty_rows::{ExportDuties, Prohibition};
use super::export_rows::{Containment, Overrides};
use super::local_rows::{AndUnion, MissingFact};
use super::parse_rows::{RefusesBroken, RoundTrip};
use super::table_rows::{Choice, Deterministic, Duties, Floor, Unstated};

/// The rows L1 to L13, for every table of known licenses.
#[derive(Clone, Copy, Debug)]
pub struct LicenseSuite;

impl<F: Fixture> Suite<F> for LicenseSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("license")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(RoundTrip),
            Box::new(RefusesBroken),
            Box::new(Unstated),
            Box::new(Choice),
            Box::new(AndUnion),
            Box::new(MissingFact),
            Box::new(Deterministic),
            Box::new(Containment),
            Box::new(Overrides),
            Box::new(Duties),
            Box::new(Floor),
            Box::new(ExportDuties),
            Box::new(Prohibition),
        ]
    }
}
