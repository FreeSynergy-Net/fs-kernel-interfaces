//! The operator that joins many inputs into one output.
//!
//! Pattern: Strategy - a trait now, code when a first user comes (vote count, "two of three approvals arrived").

use crate::{Operator, OperatorNo};

/// Pattern: Strategy - an aggregator is a gate that takes many inputs to one output (it may hold them for a short time). It takes many inputs and gives one output. TRAIT ONLY: this crate has no implementation.
pub trait Aggregator<I>: Operator {
    /// What comes out.
    type Output;

    /// The one output of `inputs`, or the no of this aggregator.
    ///
    /// # Errors
    /// [`OperatorNo`] naming this aggregator and a code.
    fn aggregate(&self, inputs: &[I]) -> Result<Self::Output, OperatorNo>;
}
