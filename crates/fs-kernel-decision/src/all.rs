//! AND over a list of rules of one kind.
//!
//! Pattern: Composite - many rules answer as one rule.

use fs_types::TypeProblem;

use crate::{Decide, DecideAsync, Deciding, Ruling};

/// Pattern: Composite - AND, asked left to right, stops at the first no (the parts after it are not asked).
///
/// Yes carries the results of the parts that said yes, in order; no is the first no. A part that has no say is skipped;
/// if none has a say the answer is nothing. Whoever needs a say from one certain part asks that part for itself: its
/// silence does not take away the yes of another.
#[derive(Clone, Debug)]
pub struct All<D>(Vec<D>);

impl<D> All<D> {
    /// All of `parts`.
    ///
    /// # Errors
    /// `Empty`: an AND over nothing is refused.
    pub fn of(parts: Vec<D>) -> Result<Self, TypeProblem> {
        if parts.is_empty() {
            return Err(TypeProblem::Empty);
        }
        Ok(Self(parts))
    }
}

/// One more part.
fn add<Y, N>(so_far: Ruling<Vec<Y>, N>, next: Ruling<Y, N>) -> Ruling<Vec<Y>, N> {
    so_far.and(next.map_yes(|result| vec![result]), |mut results, more| {
        results.extend(more);
        results
    })
}

impl<G: ?Sized, D: Decide<G>> Decide<G> for All<D> {
    type Yes = Vec<D::Yes>;
    type No = D::No;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        let mut so_far = Ruling::Nothing;
        for part in &self.0 {
            so_far = add(so_far, part.decide(given));
            if so_far.is_no() {
                break;
            }
        }
        so_far
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for All<D> {
    type Yes = Vec<D::Yes>;
    type No = D::No;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let mut so_far = Ruling::Nothing;
            for part in &self.0 {
                so_far = add(so_far, part.decide_async(given).await);
                if so_far.is_no() {
                    break;
                }
            }
            so_far
        })
    }
}
