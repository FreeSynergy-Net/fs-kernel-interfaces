//! The rule with no say.
//!
//! Pattern: Null Object - a rule where one is wanted and there is nothing to say.

use std::marker::PhantomData;

use crate::{Decide, DecideAsync, Deciding, Ruling, Why};

/// Pattern: Null Object - always nothing, about anything. There is deliberately no rule that always says yes.
#[derive(Clone, Copy, Debug)]
pub struct Abstain<Y, N>(PhantomData<fn() -> (Y, N)>);

impl<Y, N> Abstain<Y, N> {
    /// The rule.
    #[must_use]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<Y, N> Default for Abstain<Y, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<G: ?Sized, Y, N: Why> Decide<G> for Abstain<Y, N> {
    type Yes = Y;
    type No = N;

    fn decide(&self, _given: &G) -> Ruling<Y, N> {
        Ruling::Nothing
    }
}

impl<G: ?Sized, Y, N: Why> DecideAsync<G> for Abstain<Y, N> {
    type Yes = Y;
    type No = N;

    fn decide_async<'a>(&'a self, _given: &'a G) -> Deciding<'a, Y, N> {
        Box::pin(std::future::ready(Ruling::Nothing))
    }
}
