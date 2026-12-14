//! Licenses that cannot be joined.
//!
//! Pattern: Strategy - the reason answers for itself (`Why`).

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

use crate::kinds::Conflicting;

/// Pattern: Value Object + Strategy (`Why`) - the sources of an export share nothing: joined, they allow no action at
/// all although at least one of them allows some.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict;

impl Why for Conflict {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Conflicting
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("license.conflict")
    }
}
