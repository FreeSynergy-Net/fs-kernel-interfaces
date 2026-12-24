//! The operator that picks one way.
//!
//! Pattern: Strategy - the outputs are matched, exactly one is taken.

use crate::{Operator, OperatorNo, ReasonCode};

/// The code of a router that matched no output.
pub const ROUTER_NONE: ReasonCode = ReasonCode::fixed("router.none");
/// The code of a router that matched two or more outputs (ambiguous).
pub const ROUTER_AMBIGUOUS: ReasonCode = ReasonCode::fixed("router.ambiguous");

/// Pattern: Strategy - a router is a gate that sends the input to exactly one output, or refuses. It sends its input to EXACTLY ONE of several outputs. The implementor only lists
/// [`matches`](Self::matches); [`route`](Self::route) is the one place that takes one: no match and two matches are a
/// refusal (never none silently, never the first of two).
pub trait Router<G: ?Sized>: Operator {
    /// One output.
    type Output;

    /// Every output whose condition holds for `given`: pure, no write.
    fn matches(&self, given: &G) -> Vec<Self::Output>;

    /// The one output, or a refusal naming this router: [`ROUTER_NONE`] or [`ROUTER_AMBIGUOUS`].
    ///
    /// # Errors
    /// [`OperatorNo`] when not exactly one output matches.
    fn route(&self, given: &G) -> Result<Self::Output, OperatorNo> {
        let mut found = self.matches(given);
        match (found.pop(), found.is_empty()) {
            (Some(only), true) => Ok(only),
            (None, _) => Err(OperatorNo::new(self, ROUTER_NONE)),
            (Some(_), false) => Err(OperatorNo::new(self, ROUTER_AMBIGUOUS)),
        }
    }
}
