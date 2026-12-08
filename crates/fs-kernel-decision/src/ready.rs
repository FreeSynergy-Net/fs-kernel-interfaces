//! The synchronous rule where an asynchronous one is wanted.
//!
//! Pattern: Adapter - one object that makes a rule of one kind usable as the other.

use crate::{Decide, DecideAsync, Deciding, Ruling};

/// Pattern: Adapter - a sync rule used where an async one is wanted; it stays a sync rule too.
///
/// The ruling is the one of the rule inside; the future is ready at its first poll.
#[derive(Clone, Copy, Debug)]
pub struct Ready<D>(pub D);

impl<G: ?Sized, D: Decide<G>> Decide<G> for Ready<D> {
    type Yes = D::Yes;
    type No = D::No;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        self.0.decide(given)
    }
}

impl<G: ?Sized, D: Decide<G>> DecideAsync<G> for Ready<D> {
    type Yes = D::Yes;
    type No = D::No;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move { self.0.decide(given) })
    }
}
