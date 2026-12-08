//! One rule deciding on the result of another.
//!
//! Pattern: Pipes and Filters - the result of one stage is the input of the next.

use crate::{Decide, DecideAsync, Deciding, Either, Ruling, Stage};

/// Pattern: Pipes and Filters - the second rule decides on the result of the first one.
///
/// Anything but a yes of the first stops there and the second is not asked; no says at which stage ([`Stage`]).
#[derive(Clone, Copy, Debug)]
pub struct Then<A, B>(pub A, pub B);

impl<G: ?Sized, A: Decide<G>, B: Decide<A::Yes>> Decide<G> for Then<A, B> {
    type Yes = B::Yes;
    type No = Stage<A::No, B::No>;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        match self.0.decide(given).map_no(Either::First).onward() {
            Ok(result) => self.1.decide(&result).map_no(Either::Second),
            Err(stopped) => stopped,
        }
    }
}

impl<G: ?Sized, A: DecideAsync<G>, B: DecideAsync<A::Yes>> DecideAsync<G> for Then<A, B> {
    type Yes = B::Yes;
    type No = Stage<A::No, B::No>;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let first = self.0.decide_async(given).await;
            match first.map_no(Either::First).onward() {
                Ok(result) => self.1.decide_async(&result).await.map_no(Either::Second),
                Err(stopped) => stopped,
            }
        })
    }
}
