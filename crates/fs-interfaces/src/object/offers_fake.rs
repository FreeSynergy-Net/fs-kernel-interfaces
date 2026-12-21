//! A source of offers that answers a fixed list.
//!
//! Pattern: Null Object / Fake - the answer is the list it was given; test equipment, behind the cargo feature `fake`.

use super::{Offers, OffersScope, OffersSource, Reply, Resolved};

/// Pattern: Fake - answers every scope with the same resolved answers.
#[derive(Clone, Debug, Default)]
pub struct FakeOffers {
    answers: Vec<Resolved>,
}

impl FakeOffers {
    /// A source that answers `answers` for every scope.
    #[must_use]
    pub fn answering(answers: Vec<Resolved>) -> Self {
        Self { answers }
    }
}

impl OffersSource for FakeOffers {
    fn offers(&self, _scope: &OffersScope) -> Reply<'_, Offers> {
        let offers = Offers::from_resolved(self.answers.clone());
        Box::pin(async move { Ok(offers) })
    }
}
