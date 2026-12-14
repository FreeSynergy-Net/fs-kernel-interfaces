//! An export license that is looser than a source.
//!
//! Pattern: Strategy - the reason answers for itself (`Why`).

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

use crate::kinds::Conflicting;
use crate::{Action, Basis, Duty, Operand};

/// How a license is looser than another (a closed set: the three things a license can loosen).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loosening {
    /// It grants an action the source does not grant, or one the source prohibits.
    Grants,
    /// It drops a duty the source requires.
    DropsDuty(Duty),
    /// It drops or widens a constraint of the source on this operand.
    Loosens(Operand),
}

/// Pattern: Value Object - the first thing found in which a license is looser than a source: the action and the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excess {
    action: Action,
    how: Loosening,
}

impl Excess {
    /// The license is looser on `action`, in the way `how`.
    #[must_use]
    pub fn on(action: Action, how: Loosening) -> Self {
        Self { action, how }
    }

    /// The action concerned.
    #[must_use]
    pub fn action(&self) -> &Action {
        &self.action
    }

    /// The way it is looser.
    #[must_use]
    pub fn how(&self) -> &Loosening {
        &self.how
    }
}

/// Pattern: Result Object + Strategy (`Why`) - the no of [`License::accepts_export`](crate::License::accepts_export): the
/// chosen license is looser than this source, here is where.
#[derive(Clone, Debug, PartialEq)]
pub struct Looser {
    excess: Excess,
    source: Basis,
}

impl Looser {
    /// The chosen license is looser than `source` by `excess`.
    #[must_use]
    pub fn than(source: Basis, excess: Excess) -> Self {
        Self { excess, source }
    }

    /// Where it is looser.
    #[must_use]
    pub fn excess(&self) -> &Excess {
        &self.excess
    }

    /// The source it is looser than.
    #[must_use]
    pub fn source(&self) -> &Basis {
        &self.source
    }
}

impl Why for Looser {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Conflicting
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("license.looser")
    }
}
