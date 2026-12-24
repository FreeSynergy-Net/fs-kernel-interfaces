//! What an implementor of the operator family hands the kit.
//!
//! Pattern: Strategy - the implementor supplies its operators and samples behind one trait; the rows know no operator.

use std::fmt::Debug;

use crate::{Distributor, Filter, Router};

/// Pattern: Strategy - one filter, one router and one distributor over the same input, as the kit sees them.
pub trait OperatorFixture {
    /// What the operators are asked about.
    type Given;
    /// What the router takes and the distributor lists.
    type Item: Clone + Debug + PartialEq;

    /// The filter under test.
    fn filter(&self) -> &dyn Filter<Self::Given>;

    /// The router under test.
    fn router(&self) -> &dyn Router<Self::Given, Output = Self::Item>;

    /// The distributor under test.
    fn distributor(&self) -> &dyn Distributor<Self::Given, Recipient = Self::Item>;

    /// Sample inputs, at least one: the filter says yes, no and open over them, the router takes one.
    fn givens(&self) -> &[Self::Given];

    /// An input that TWO outputs of the router match; `None` fails the row `OPERATOR_ROUTER_AMBIGUOUS`.
    fn ambiguous(&self) -> Option<&Self::Given>;

    /// How many writes the world behind the operators has seen so far; operators with no world: 0.
    fn writes(&self) -> usize;
}
