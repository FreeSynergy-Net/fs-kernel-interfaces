//! The operator that judges.
//!
//! Pattern: Specification - a filter is a condition over its input; its answer has three values.

use crate::{Answer, Operator, OperatorNo, ReasonCode, Ruling};

/// Pattern: Specification - a filter is a gate that answers yes, no or open (the guard is a filter in security mode). It judges its input with the three values of [`Answer`] (Kleene: `Open` is "not decided",
/// NOT of `Open` is `Open`). Both an allow-list and a deny-list may be a filter; the security child (the guard, in
/// `fs-kernel-guard-contract`) allows only allow-lists and has no NOT.
///
/// A filter is the filter KIND of a [`Condition`](crate::Condition) (yes, no, null): it adds a kind and a version
/// ([`Operator`]) and the answer [`Answer`]. There is no conversion between [`Answer`] and a condition.
pub trait Filter<G: ?Sized>: Operator {
    /// The answer about `given`: pure, no write.
    fn judge(&self, given: &G) -> Answer;

    /// The same judgment as a ruling that names this filter when it says no: yes carries nothing, no carries
    /// [`OperatorNo`] with this kind and `code`, and an `Open` answer is [`Ruling::Nothing`] (never a yes).
    fn ruling(&self, given: &G, code: &ReasonCode) -> Ruling<(), OperatorNo> {
        match self.judge(given) {
            Answer::Yes => Ruling::Yes(()),
            Answer::No => Ruling::No(OperatorNo::new(self, code.clone())),
            Answer::Open => Ruling::Nothing,
        }
    }
}
