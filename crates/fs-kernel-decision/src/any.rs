//! OR over a list of rules of one kind.
//!
//! Pattern: Composite - many rules answer as one rule.

use fs_types::TypeProblem;

use crate::{Decide, DecideAsync, Deciding, Reasons, Ruling};

/// Pattern: Composite - OR, asked left to right, stops at the first yes (the parts after it are not asked).
///
/// Yes is the first yes; no carries every reason ([`Reasons`]). A part that has no say is skipped; if none has a say the
/// answer is nothing; without a yes, one part that is not ready yet keeps the whole answer waiting.
#[derive(Clone, Debug)]
pub struct Any<D>(Vec<D>);

impl<D> Any<D> {
    /// Any of `parts`.
    ///
    /// # Errors
    /// `Empty`: an OR over nothing is refused.
    pub fn of(parts: Vec<D>) -> Result<Self, TypeProblem> {
        if parts.is_empty() {
            return Err(TypeProblem::Empty);
        }
        Ok(Self(parts))
    }
}

/// One more part.
fn add<Y, N: crate::Why>(
    so_far: Ruling<Y, Reasons<N>>,
    next: Ruling<Y, N>,
) -> Ruling<Y, Reasons<N>> {
    so_far.or(next.map_no(Reasons::one), Reasons::join)
}

impl<G: ?Sized, D: Decide<G>> Decide<G> for Any<D> {
    type Yes = D::Yes;
    type No = Reasons<D::No>;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        let mut so_far = Ruling::Nothing;
        for part in &self.0 {
            so_far = add(so_far, part.decide(given));
            if so_far.is_yes() {
                break;
            }
        }
        so_far
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for Any<D> {
    type Yes = D::Yes;
    type No = Reasons<D::No>;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let mut so_far = Ruling::Nothing;
            for part in &self.0 {
                so_far = add(so_far, part.decide_async(given).await);
                if so_far.is_yes() {
                    break;
                }
            }
            so_far
        })
    }
}
