//! The type `FakeProposals`, its seat and its helpers.
//!
//! Pattern: Fake (in-memory state behind one lock, shared by every handle).

use crate::proposals_v1::{
    Audience, Booked, Denied, Error, Measure, PersonRef, Proposal, Reference, Result,
};
use fs_kernel_fixture_kit::{FixtureSeat, Supported};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub(super) struct Inner {
    pub seat: Option<PersonRef>,
    pub items: Vec<Proposal>,
    pub bookings: Vec<Booked>,
    pub counter: i64,
}

/// One home of proposals. Every clone shares the state and the seat.
#[derive(Clone, Default)]
pub struct FakeProposals {
    inner: Arc<Mutex<Inner>>,
}

impl FakeProposals {
    /// An empty home with nobody asking.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait::async_trait]
impl FixtureSeat<PersonRef> for FakeProposals {
    async fn act_as(&self, who: &PersonRef) -> Supported {
        self.lock().seat = Some(who.clone());
        Supported::Done
    }
}

impl Inner {
    /// The asker, or `Forbidden` when nobody sits.
    pub(super) fn asker(&self, capability: &'static str) -> Result<PersonRef> {
        self.seat.clone().ok_or(Error::Forbidden {
            capability,
            why: Denied::NotParty,
        })
    }

    pub(super) fn tick(&mut self) -> i64 {
        self.counter += 1;
        self.counter
    }

    /// What is booked at the intent.
    pub(super) fn booked_at(&self, intent: &Reference, zero: &Measure) -> Measure {
        self.bookings
            .iter()
            .filter(|b| &b.intent == intent)
            .fold(zero.clone(), |sum, b| {
                sum.checked_add(&b.amount).unwrap_or(sum)
            })
    }

    /// The proposal as the asker sees it (with the derived `committed`), or `None` if they may not read it.
    pub(super) fn view(&self, p: &Proposal, asker: &PersonRef) -> Option<Proposal> {
        let mine = p.attributed_to.id == asker.id;
        let open_to_me = match &p.audience {
            Audience::Public => true,
            Audience::Recipients(r) => r.contains(&asker.id),
        };
        if !mine && (!open_to_me || p.state == crate::proposals_v1::ProposalState::Draft) {
            return None;
        }
        let mut out = p.clone();
        let zero = Measure::new(
            fs_types::Decimal::from_i64(0),
            p.primary.amount.unit.clone(),
        );
        out.committed = self.booked_at(&p.primary.id, &zero);
        Some(out)
    }
}
