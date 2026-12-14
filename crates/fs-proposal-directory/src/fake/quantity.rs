//! `IntentQuantity` of the fake.
//!
//! Pattern: Fake behind the Capability object; bookings are kept per key, the sum is derived (never stored).

use super::state::FakeProposals;
use crate::proposals_v1::{
    Booked, Clash, Error, IntentQuantity, Key, Measure, ProposalState, Reference, Result, Utc,
};
use async_trait::async_trait;
use std::cmp::Ordering;

#[async_trait]
impl IntentQuantity for FakeProposals {
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked> {
        let mut g = self.lock();
        let p = g
            .items
            .iter()
            .find(|p| &p.primary.id == intent)
            .ok_or(Error::NotFound)?;
        if p.state != ProposalState::Open {
            return Err(Error::Conflict(Clash::WrongState));
        }
        let total = p.primary.amount.clone();
        if let Some(b) = g.bookings.iter().find(|b| &b.key == key) {
            return if &b.intent == intent && &b.amount == amount {
                Ok(b.clone())
            } else {
                Err(Error::Conflict(Clash::HoldMismatch))
            };
        }
        let after = g
            .booked_at(
                intent,
                &Measure::new(fs_types::Decimal::from_i64(0), total.unit.clone()),
            )
            .checked_add(amount);
        let fits = after
            .and_then(|a| a.compare(&total))
            .is_ok_and(|o| o != Ordering::Greater);
        if !fits {
            return Err(Error::Conflict(Clash::NotEnough {
                positions: vec![key.position],
            }));
        }
        let at = Utc::from_millis(g.tick());
        let b = Booked {
            key: key.clone(),
            intent: intent.clone(),
            amount: amount.clone(),
            at,
        };
        g.bookings.push(b.clone());
        Ok(b)
    }

    async fn release(&self, key: &Key) -> Result<()> {
        self.lock().bookings.retain(|b| &b.key != key);
        Ok(())
    }

    async fn booked(&self, key: &Key) -> Result<Option<Booked>> {
        Ok(self.lock().bookings.iter().find(|b| &b.key == key).cloned())
    }
}
