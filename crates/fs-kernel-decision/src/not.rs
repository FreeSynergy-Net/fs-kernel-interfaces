//! The negation of a rule.
//!
//! Pattern: Decorator - a rule around a rule that turns its answer.

use std::fmt::Debug;

use crate::{Contrary, Decide, DecideAsync, Deciding, Ruling};

/// Pattern: Decorator - NOT: yes carries the reason of the rule inside, no says that the rule inside held
/// ([`Contrary`]); nothing and not-yet stay. It turns a no into a yes, so a gate never wraps one of its steps in it.
#[derive(Clone, Copy, Debug)]
pub struct Not<D>(pub D);

impl<G: ?Sized, D: Decide<G>> Decide<G> for Not<D>
where
    D::Yes: Debug + Send + Sync,
{
    type Yes = D::No;
    type No = Contrary<D::Yes>;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        self.0.decide(given).not()
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for Not<D>
where
    D::Yes: Debug + Send + Sync,
{
    type Yes = D::No;
    type No = Contrary<D::Yes>;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move { self.0.decide_async(given).await.not() })
    }
}
