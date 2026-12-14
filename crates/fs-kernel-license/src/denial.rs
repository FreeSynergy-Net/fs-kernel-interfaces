//! Why a license says no.
//!
//! Pattern: Strategy - every reason answers for itself (`Why`).

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

use crate::Action;
use crate::kinds::Forbidden;

/// The two ways a license says no (a closed set: the license grants it, or it does not).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    /// A prohibition applies.
    Prohibited,
    /// Nothing permits it: what a license does not state is not allowed.
    NotPermitted,
}

/// Pattern: Result Object + Strategy (`Why`) - a no of [`License::may`](crate::License::may): which action, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied {
    action: Action,
    denial: Denial,
}

impl Denied {
    /// The no to `action`, for `denial`.
    #[must_use]
    pub fn new(action: Action, denial: Denial) -> Self {
        Self { action, denial }
    }

    /// The action that was refused.
    #[must_use]
    pub fn action(&self) -> &Action {
        &self.action
    }

    /// Why it was refused.
    #[must_use]
    pub fn denial(&self) -> Denial {
        self.denial
    }
}

impl Why for Denied {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        match self.denial {
            Denial::Prohibited => ReasonCode::fixed("license.prohibited"),
            Denial::NotPermitted => ReasonCode::fixed("license.not-permitted"),
        }
    }
}
