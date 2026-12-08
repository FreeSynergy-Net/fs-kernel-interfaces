//! The reason of a negation.
//!
//! Pattern: Strategy - this reason answers for itself.

use std::fmt::Debug;

use fs_kernel_registry::Keyed;

use crate::{ProblemKind, ReasonCode, Status, Why};

/// The word of the kind and of the code.
const HELD: &str = "condition-held";

/// Pattern: Strategy - the kind of problem of a negation: what had not to hold did (`condition-held`, 409).
#[derive(Debug, Clone, Copy)]
pub struct ConditionHeld;

impl Keyed for ConditionHeld {
    fn key(&self) -> &'static str {
        HELD
    }
}

impl ProblemKind for ConditionHeld {
    fn status(&self) -> Status {
        const CONFLICT: Status = Status::fixed(409);
        CONFLICT
    }
}

/// Pattern: Strategy - why a [`Not`](crate::Not) says no: the rule inside said yes, with this result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contrary<Y>(Y);

impl<Y> Contrary<Y> {
    pub(crate) fn new(held: Y) -> Self {
        Self(held)
    }

    /// The result of the rule that held.
    #[must_use]
    pub fn held(&self) -> &Y {
        &self.0
    }
}

impl<Y: Debug + Send + Sync> Why for Contrary<Y> {
    fn kind(&self) -> &'static dyn ProblemKind {
        &ConditionHeld
    }

    fn code(&self) -> ReasonCode {
        const CODE: ReasonCode = ReasonCode::fixed(HELD);
        CODE
    }
}
