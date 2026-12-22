//! The constraint "until a date".
//!
//! Pattern: Specification - one constraint (odrl:dateTime, at most) answers from the use context.

use std::any::Any;

use fs_kernel_decision::Ruling;
use fs_kernel_types::Utc;

use crate::constraint::{incomparable, unknown_fact};
use crate::{Constraint, Operand, Unmet, UseContext};

/// Pattern: Specification - the use must happen at or before a time (ODRL left operand `odrl:dateTime`, operator
/// `lteq`).
#[derive(Clone, Debug)]
pub struct Until {
    operand: Operand,
    end: Utc,
}

impl Until {
    /// At or before `end`; `operand` is the word of the left operand (`odrl:dateTime`).
    #[must_use]
    pub fn new(operand: Operand, end: Utc) -> Self {
        Self { operand, end }
    }
}

impl Constraint for Until {
    fn operand(&self) -> &Operand {
        &self.operand
    }

    fn holds(&self, around: &UseContext) -> Ruling<(), Unmet> {
        match around.when() {
            None => unknown_fact("use.at"),
            Some(at) if at <= self.end => Ruling::Yes(()),
            Some(_) => Ruling::No(Unmet::on(self.operand.clone())),
        }
    }

    fn within(&self, other: &dyn Constraint) -> Ruling<(), Unmet> {
        match other.as_any().downcast_ref::<Self>() {
            Some(theirs) if theirs.operand == self.operand && self.end <= theirs.end => {
                Ruling::Yes(())
            }
            Some(theirs) if theirs.operand == self.operand => {
                Ruling::No(Unmet::on(self.operand.clone()))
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
