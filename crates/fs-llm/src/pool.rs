//! The shared money cap of an account, and a reservation against it.
//!
//! Pattern: Reservation (check-and-add under one lock, settle after). Two turns that run at once cannot both fit into the
//! remainder. Checked arithmetic on `Measure`; a different currency is refused, never converted.

use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_types::{Decimal, Measure, UnitRef};

/// Why a reservation or a cost could not be made.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetRefusal {
    /// The amount does not fit into what is left of the cap.
    DoesNotFit,
    /// A cap exists but the model has no (complete) price: the cost cannot be bounded.
    PriceMissing,
    /// A price and a cap count in different currencies, or a value is no money.
    CurrencyMismatch,
    /// Exact arithmetic overflowed.
    Arithmetic,
}

#[derive(Debug)]
struct Ledger {
    cap: Measure,
    used: Measure,
}

/// Pattern: Reservation - the money an account may still spend, shared by every turn of it (wrap in `Arc`).
#[derive(Debug)]
pub struct AccountCap {
    ledger: Mutex<Ledger>,
}

/// Pattern: Reservation - an amount held against an [`AccountCap`]; settled with the actual cost, or kept as it is.
#[derive(Debug)]
pub struct Reservation {
    pool: Arc<AccountCap>,
    held: Measure,
}

impl AccountCap {
    /// A cap of `cap` with nothing used. `None` when `cap` is not money.
    #[must_use]
    pub fn new(cap: Measure) -> Option<Arc<Self>> {
        if !cap.is_money() {
            return None;
        }
        let zero = Measure::new(Decimal::from_i64(0), cap.unit.clone());
        Some(Arc::new(Self {
            ledger: Mutex::new(Ledger { cap, used: zero }),
        }))
    }

    /// The unit the cap counts in.
    #[must_use]
    pub fn unit(&self) -> UnitRef {
        self.lock().cap.unit.clone()
    }

    /// What is held or spent so far.
    #[must_use]
    pub fn used(&self) -> Measure {
        self.lock().used.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Ledger> {
        self.ledger.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Hold `amount`: ONE atomic check-and-add.
    ///
    /// # Errors
    /// `CurrencyMismatch`, `Arithmetic`, `DoesNotFit` (nothing is held then).
    pub fn reserve(self: &Arc<Self>, amount: &Measure) -> Result<Reservation, BudgetRefusal> {
        let mut ledger = self.lock();
        let total = ledger
            .used
            .checked_add(amount)
            .map_err(|_| BudgetRefusal::CurrencyMismatch)?;
        if total
            .compare(&ledger.cap)
            .map_err(|_| BudgetRefusal::CurrencyMismatch)?
            == std::cmp::Ordering::Greater
        {
            return Err(BudgetRefusal::DoesNotFit);
        }
        ledger.used = total;
        Ok(Reservation {
            pool: Arc::clone(self),
            held: amount.clone(),
        })
    }
}

impl Reservation {
    /// What is held.
    #[must_use]
    pub fn held(&self) -> &Measure {
        &self.held
    }

    /// Replace the hold by the actual cost `actual` (more or less; a cost over the hold is recorded, never hidden).
    /// A cost in another currency leaves the hold as it is (fail closed).
    pub fn settle(self, actual: &Measure) {
        let mut ledger = self.pool.lock();
        if let Ok(rest) = ledger.used.checked_sub(&self.held)
            && let Ok(next) = rest.checked_add(actual)
        {
            ledger.used = next;
        }
    }
}
