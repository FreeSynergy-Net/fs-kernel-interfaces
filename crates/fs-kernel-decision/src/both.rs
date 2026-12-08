//! AND of two different rules.
//!
//! Pattern: Composite - two rules answer as one rule.

use crate::{Decide, DecideAsync, Deciding, Either, Ruling, Why};

/// Pattern: Composite - AND of two different rules, the first asked first; after its no the second is not asked.
///
/// Yes carries both results, so it needs both rules to say yes: unlike [`All`](crate::All), a side that has no say
/// leaves no result to carry, and the answer is then nothing (or the other side's no or not-yet).
#[derive(Clone, Copy, Debug)]
pub struct Both<A, B>(pub A, pub B);

/// The two results as far as they are there.
type Halves<A, B> = (Option<A>, Option<B>);

fn first<A, B, N: Why, M: Why>(ruling: Ruling<A, N>) -> Ruling<Halves<A, B>, Either<N, M>> {
    ruling
        .map_yes(|result| (Some(result), None))
        .map_no(Either::First)
}

fn then_second<A, B, N: Why, M: Why>(
    so_far: Ruling<Halves<A, B>, Either<N, M>>,
    ruling: Ruling<B, M>,
) -> Ruling<(A, B), Either<N, M>> {
    let next = ruling
        .map_yes(|result| (None, Some(result)))
        .map_no(Either::Second);
    match so_far.and(next, |left, right| (left.0, right.1)).onward() {
        Ok((Some(left), Some(right))) => Ruling::Yes((left, right)),
        Ok(_) => Ruling::Nothing,
        Err(stopped) => stopped,
    }
}

impl<G: ?Sized, A: Decide<G>, B: Decide<G>> Decide<G> for Both<A, B> {
    type Yes = (A::Yes, B::Yes);
    type No = Either<A::No, B::No>;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        let so_far = first(self.0.decide(given));
        if so_far.is_no() {
            return then_second(so_far, Ruling::Nothing);
        }
        then_second(so_far, self.1.decide(given))
    }
}

impl<G: ?Sized, A: DecideAsync<G>, B: DecideAsync<G>> DecideAsync<G> for Both<A, B> {
    type Yes = (A::Yes, B::Yes);
    type No = Either<A::No, B::No>;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let so_far = first(self.0.decide_async(given).await);
            if so_far.is_no() {
                return then_second(so_far, Ruling::Nothing);
            }
            then_second(so_far, self.1.decide_async(given).await)
        })
    }
}
