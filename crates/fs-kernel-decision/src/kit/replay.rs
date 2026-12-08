//! The rule the laws are run with.
//!
//! Pattern: Test Double (a stub) - it says what it was given. Private to the kit on purpose: it can say yes whatever it
//! is asked, and no such rule leaves this crate (a gate never opens by a constant).

use std::future::ready;

use crate::{Decide, DecideAsync, Deciding, Ruling, Why};

/// Answers the ruling it holds.
pub(super) struct Replay<Y, N>(pub(super) Ruling<Y, N>);

impl<Y: Clone + Send + Sync, N: Why + Clone> Decide<()> for Replay<Y, N> {
    type Yes = Y;
    type No = N;

    fn decide(&self, (): &()) -> Ruling<Y, N> {
        self.0.clone()
    }
}

impl<Y: Clone + Send + Sync, N: Why + Clone> DecideAsync<()> for Replay<Y, N> {
    type Yes = Y;
    type No = N;

    fn decide_async<'a>(&'a self, given: &'a ()) -> Deciding<'a, Y, N> {
        Box::pin(ready(self.decide(given)))
    }
}
