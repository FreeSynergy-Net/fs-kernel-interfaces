//! The operator that changes what goes through.
//!
//! Pattern: Strategy - one conversion behind one trait.

use crate::{Operator, OperatorNo};

/// Pattern: Strategy - a transformer is a gate that passes the input changed. It takes an input and gives it changed (a format conversion). Its own checks are filters
/// BEFORE it; a guard judges the FINAL form, so a transformer after a guard is followed by the guard again (card K1 of the paper).
pub trait Transformer<I: ?Sized>: Operator {
    /// What comes out.
    type Output;

    /// The changed input, or the no of this transformer.
    ///
    /// # Errors
    /// [`OperatorNo`] naming this transformer and a code.
    fn transform(&self, input: &I) -> Result<Self::Output, OperatorNo>;
}
