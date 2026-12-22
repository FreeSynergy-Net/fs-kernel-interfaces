//! OR over a list of rules of one kind.
//!
//! Pattern: Composite - many rules answer as one rule.

use fs_kernel_types::TypeProblem;

use crate::{Decide, DecideAsync, Deciding, Reasons, Ruling};

/// Pattern: Composite - OR, asked left to right, stops at the first yes (the parts after it are not asked).
///
/// Yes is the first yes. Without one, a part that is not ready yet keeps the whole answer waiting; else a part that has
/// no say makes it nothing; no needs every part to say no and carries every reason ([`Reasons`]).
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

/// One more part; before the first one there is no ruling.
fn add<Y, N: crate::Why>(
    so_far: Option<Ruling<Y, Reasons<N>>>,
    next: Ruling<Y, N>,
) -> Ruling<Y, Reasons<N>> {
    let next = next.map_no(Reasons::one);
    match so_far {
        None => next,
        Some(before) => before.or(next, Reasons::join),
    }
}

impl<G: ?Sized, D: Decide<G>> Decide<G> for Any<D> {
    type Yes = D::Yes;
    type No = Reasons<D::No>;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        let mut so_far = None;
        for part in &self.0 {
            let ruling = add(so_far.take(), part.decide(given));
            let decided = ruling.is_yes();
            so_far = Some(ruling);
            if decided {
                break;
            }
        }
        so_far.unwrap_or(Ruling::Nothing)
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for Any<D> {
    type Yes = D::Yes;
    type No = Reasons<D::No>;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let mut so_far = None;
            for part in &self.0 {
                let ruling = add(so_far.take(), part.decide_async(given).await);
                let decided = ruling.is_yes();
                so_far = Some(ruling);
                if decided {
                    break;
                }
            }
            so_far.unwrap_or(Ruling::Nothing)
        })
    }
}
