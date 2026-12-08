//! The rule that already has what it needs.
//!
//! Pattern: Specification - one rule is one object.

use crate::{Ruling, Why};

/// Pattern: Specification - ONE rule: the given objects in, one [`Ruling`] out; only this object knows the rule.
///
/// `G` is what the caller hands in (a Parameter Object of its objects, including the time asked for); a rule may accept
/// several `G` (several impls). Deciding is a query: it changes nothing observable, and a rule keeps no state of its own
/// between two calls. A rule that cannot read its facts answers not-yet or no, never yes.
pub trait Decide<G: ?Sized>: Send + Sync {
    /// What a yes carries: the result object.
    type Yes;
    /// Why a no: a reason object, never a sentence.
    type No: Why;

    /// The ruling about `given`.
    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No>;
}
