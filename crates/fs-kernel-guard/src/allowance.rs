//! The yes of the gate.
//!
//! Pattern: Result Object (what a yes holds on), a closed set of two matched where the module stores it.

use crate::{CallId, RiskClass};

/// Pattern: Result Object - why a call may go on: a release of its risk class holds, or the person answered "allow once"
/// to exactly this call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Allowance {
    /// A release of this class, for this participant and program, holds.
    ByRelease(RiskClass),
    /// The person allowed this one call, once.
    Once(CallId),
}
