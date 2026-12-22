//! The first rule that has a say.
//!
//! Pattern: Chain of Responsibility - each rule answers or passes on.

use fs_kernel_types::TypeProblem;

use crate::{Decide, DecideAsync, Deciding, Ruling};

/// Pattern: Chain of Responsibility - the first part that does not answer nothing decides, whatever it answers (a
/// not-yet decides too); the parts after it are not asked. If every part passes, the answer is nothing.
///
/// The ONE combinator that passes silence on: it is a fallback, so it never stands between the steps of a gate.
#[derive(Clone, Debug)]
pub struct FirstSays<D>(Vec<D>);

impl<D> FirstSays<D> {
    /// The chain of `parts`, asked in this order.
    ///
    /// # Errors
    /// `Empty`: a chain of nothing is refused.
    pub fn of(parts: Vec<D>) -> Result<Self, TypeProblem> {
        if parts.is_empty() {
            return Err(TypeProblem::Empty);
        }
        Ok(Self(parts))
    }
}

impl<G: ?Sized, D: Decide<G>> Decide<G> for FirstSays<D> {
    type Yes = D::Yes;
    type No = D::No;

    fn decide(&self, given: &G) -> Ruling<Self::Yes, Self::No> {
        self.0
            .iter()
            .map(|part| part.decide(given))
            .find(|ruling| !ruling.is_nothing())
            .unwrap_or(Ruling::Nothing)
    }
}

impl<G: ?Sized, D: DecideAsync<G>> DecideAsync<G> for FirstSays<D> {
    type Yes = D::Yes;
    type No = D::No;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move {
            for part in &self.0 {
                let ruling = part.decide_async(given).await;
                if !ruling.is_nothing() {
                    return ruling;
                }
            }
            Ruling::Nothing
        })
    }
}
