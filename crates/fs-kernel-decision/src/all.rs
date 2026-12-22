//! AND over a list of rules of one kind.
//!
//! Pattern: Composite - many rules answer as one rule.

use fs_kernel_types::TypeProblem;

use crate::{Decide, DecideAsync, Deciding, Ruling};

/// Pattern: Composite - AND, asked left to right, stops at the first no (the parts after it are not asked).
///
/// Yes needs every part to say yes and carries one result per part, in order; no is the first no. Without a no, one part
/// that has no say makes the answer nothing.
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

/// One more part; before the first one there is no ruling (and no yes to start from).
fn add<Y, N>(so_far: Option<Ruling<Vec<Y>, N>>, next: Ruling<Y, N>) -> Ruling<Vec<Y>, N> {
    let next = next.map_yes(|result| vec![result]);
    match so_far {
        None => next,
        Some(before) => before.and(next, |mut results, more| {
            results.extend(more);
            results
        }),
    }
}

impl<G: ?Sized, D: Decide<G>> Decide<G> for All<D> {
    type Yes = Vec<D::Yes>;
    type No = D::No;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        let mut so_far = None;
        for part in &self.0 {
            let ruling = add(so_far.take(), part.decide(given));
            let decided = ruling.is_no();
            so_far = Some(ruling);
            if decided {
                break;
            }
        }
        so_far.unwrap_or(Ruling::Nothing)
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for All<D> {
    type Yes = Vec<D::Yes>;
    type No = D::No;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            let mut so_far = None;
            for part in &self.0 {
                let ruling = add(so_far.take(), part.decide_async(given).await);
                let decided = ruling.is_no();
                so_far = Some(ruling);
                if decided {
                    break;
                }
            }
            so_far.unwrap_or(Ruling::Nothing)
        })
    }
}
