//! A source of offers that answers a fixed list.
//!
//! Pattern: Null Object / Fake - the answer is the list it was given; test equipment, behind the cargo feature `fake`.

use super::{Offers, OffersScope, OffersSource, Reply, Resolved};
use crate::module::RecordId;
use fs_kernel_types::contract_name::KindName;

/// Pattern: Fake - answers every scope with the same resolved answers.
#[derive(Clone, Debug, Default)]
pub struct FakeOffers {
    answers: Vec<Resolved>,
    kinds: Option<Vec<KindName>>,
    hidden: Vec<RecordId>,
}

impl FakeOffers {
    /// A source that answers `answers` for every scope.
    #[must_use]
    pub fn answering(answers: Vec<Resolved>) -> Self {
        Self {
            answers,
            kinds: None,
            hidden: Vec::new(),
        }
    }

    /// Only these kinds exist; any other kind answers [`Offers::none`].
    #[must_use]
    pub fn knowing(mut self, kinds: Vec<KindName>) -> Self {
        self.kinds = Some(kinds);
        self
    }

    /// The asker may not see `record`: its scope answers [`Offers::none`], like an unknown kind.
    #[must_use]
    pub fn hiding(mut self, record: RecordId) -> Self {
        self.hidden.push(record);
        self
    }
}

impl OffersSource for FakeOffers {
    fn offers(&self, scope: &OffersScope) -> Reply<'_, Offers> {
        let unknown = self
            .kinds
            .as_ref()
            .is_some_and(|kinds| !kinds.contains(scope.kind()));
        let hidden = scope
            .record()
            .is_some_and(|record| self.hidden.contains(record));
        let offers = if unknown || hidden {
            Offers::none()
        } else {
            Offers::from_resolved(self.answers.clone())
        };
        Box::pin(async move { Ok(offers) })
    }
}
