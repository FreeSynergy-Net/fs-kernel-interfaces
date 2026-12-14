//! A constraint that does not hold.
//!
//! Pattern: Strategy - the reason says what it is (`Why`).

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

use crate::Operand;
use crate::kinds::Forbidden;

/// Pattern: Value Object + Strategy (`Why`) - the constraint on `operand` does not hold around this use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unmet {
    operand: Operand,
}

impl Unmet {
    /// The constraint on `operand` is not met.
    #[must_use]
    pub fn on(operand: Operand) -> Self {
        Self { operand }
    }

    /// What the constraint looked at.
    #[must_use]
    pub fn operand(&self) -> &Operand {
        &self.operand
    }
}

impl Why for Unmet {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("constraint.unmet")
    }
}
