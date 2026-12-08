//! The fake `IntentQuantity` of the kit test.
//! Pattern: Fake (test double) with switchable faults.
use std::sync::Mutex;

use super::Fault;
use super::source::id;
use crate::common::{eur, one};
use fs_proposal_directory::conformance::{QuantityCase, QuantityFixture};
use fs_proposal_directory::proposals_v1::*;

/// A capacity of 3: `amount` 2 fits once, `other` 1, `too_much` 4.
pub(crate) struct Ledger {
    pub(crate) fault: Fault,
    booked: Mutex<Vec<Booked>>,
    case: QuantityCase,
}

impl Ledger {
    pub(crate) fn new() -> Self {
        Self {
            fault: Fault::None,
            booked: Mutex::new(Vec::new()),
            case: QuantityCase {
                intent: id("https://market.example/intents/open"),
                amount: one("2"),
                other: one("1"),
                too_much: one("4"),
                closed: Some(id("https://market.example/intents/closed")),
            },
        }
    }
}

#[async_trait::async_trait]
impl IntentQuantity for Ledger {
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked> {
        if Some(intent) == self.case.closed.as_ref() && self.fault != Fault::BooksClosed {
            return Err(Error::Conflict(Clash::WrongState));
        }
        let mut booked = self.booked.lock().unwrap();
        if let Some(at) = booked.iter().position(|b| b.key == *key) {
            if booked[at].amount != *amount && self.fault != Fault::OverwritesKey {
                return Err(Error::Conflict(Clash::HoldMismatch));
            }
            if self.fault != Fault::CountsTwice {
                booked[at].amount = amount.clone();
                return Ok(booked[at].clone());
            }
        }
        let mut used = amount.clone();
        if self.fault != Fault::LimitPerKey {
            for b in booked.iter().filter(|b| b.intent == *intent) {
                used = used.checked_add(&b.amount).unwrap();
            }
        }
        let over = used.compare(&one("3")).unwrap() == std::cmp::Ordering::Greater;
        if over && self.fault != Fault::NoLimit {
            return Err(Error::Conflict(Clash::NotEnough {
                positions: vec![key.position],
            }));
        }
        let new = Booked {
            key: key.clone(),
            intent: intent.clone(),
            amount: amount.clone(),
            at: Utc::parse("2026-12-08T00:00:00Z").unwrap(),
        };
        if self.fault != Fault::ForgetsBookings {
            booked.push(new.clone());
        }
        Ok(new)
    }
    async fn release(&self, key: &Key) -> Result<()> {
        if self.fault != Fault::KeepsReleased {
            let mut booked = self.booked.lock().unwrap();
            if let Some(at) = booked.iter().position(|b| b.key == *key) {
                booked.remove(at);
            }
        }
        Ok(())
    }
    async fn booked(&self, key: &Key) -> Result<Option<Booked>> {
        if self.fault == Fault::InventsBookings {
            return Ok(Some(Booked {
                key: key.clone(),
                intent: self.case.intent.clone(),
                amount: eur("1"),
                at: Utc::parse("2026-12-08T00:00:00Z").unwrap(),
            }));
        }
        let booked = self.booked.lock().unwrap();
        Ok(booked.iter().find(|b| b.key == *key).cloned())
    }
}

impl QuantityFixture for Ledger {
    fn quantity(&self) -> &dyn IntentQuantity {
        self
    }
    fn case(&self) -> &QuantityCase {
        &self.case
    }
}
