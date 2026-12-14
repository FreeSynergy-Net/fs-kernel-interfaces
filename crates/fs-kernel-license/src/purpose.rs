//! The constraint "only for these purposes".
//!
//! Pattern: Specification - one constraint (odrl:purpose, any of) answers from the use context.

use std::any::Any;

use fs_kernel_decision::Ruling;

use crate::constraint::{incomparable, unknown_fact};
use crate::{Constraint, Operand, Term, Unmet, UseContext};

/// Pattern: Specification - the use must be for one of a list of purposes (ODRL left operand `odrl:purpose`, operator
/// `isAnyOf`).
#[derive(Clone, Debug)]
pub struct Purpose {
    operand: Operand,
    allowed: Vec<Term>,
}

impl Purpose {
    /// For one of `allowed`; `operand` is the word of the left operand (`odrl:purpose`).
    #[must_use]
    pub fn any_of(operand: Operand, mut allowed: Vec<Term>) -> Self {
        allowed.sort();
        allowed.dedup();
        Self { operand, allowed }
    }
}

impl Constraint for Purpose {
    fn operand(&self) -> &Operand {
        &self.operand
    }

    fn holds(&self, around: &UseContext) -> Ruling<(), Unmet> {
        match around.purpose() {
            None => unknown_fact("use.purpose"),
            Some(purpose) if self.allowed.contains(purpose) => Ruling::Yes(()),
            Some(_) => Ruling::No(Unmet::on(self.operand.clone())),
        }
    }

    fn within(&self, other: &dyn Constraint) -> Ruling<(), Unmet> {
        match other.as_any().downcast_ref::<Self>() {
            Some(theirs) if theirs.operand == self.operand => {
                if self.allowed.iter().all(|one| theirs.allowed.contains(one)) {
                    Ruling::Yes(())
                } else {
                    Ruling::No(Unmet::on(self.operand.clone()))
                }
            }
            _ => incomparable(),
        }
    }

    fn boxed(&self) -> Box<dyn Constraint> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
