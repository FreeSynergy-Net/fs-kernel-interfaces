//! The operator that decides who gets it.
//!
//! Pattern: Strategy - it answers a list, it does nothing else.

use crate::Operator;

/// Pattern: Strategy - a distributor is a gate that decides the recipient list and sends nothing. It turns ONE input into a LIST of recipients (all, or those its condition selects). It decides
/// only WHO: it sends nothing and writes nothing. The sending is a workflow step over the list, and every single delivery
/// passes the guards on its own. Unlike a [`Router`](crate::Router), more than one output is the point.
pub trait Distributor<G: ?Sized>: Operator {
    /// One recipient.
    type Recipient;

    /// The recipients of `given`, in a stable order; empty means nobody. Pure, no write.
    fn recipients(&self, given: &G) -> Vec<Self::Recipient>;
}
