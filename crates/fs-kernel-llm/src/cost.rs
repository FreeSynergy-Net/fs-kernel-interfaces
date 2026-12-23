//! What a turn costs: the reservation before it and the settled cost after it, in exact `Measure`.
//!
//! Pattern: Value computation (pure functions). Fail closed: a price that cannot bound the cost is `PriceMissing`.

use fs_kernel_types::{Decimal, Measure};

use crate::ask::TurnAsk;
use crate::model::Price;
use crate::pool::BudgetRefusal;
use crate::usage::{CachedInInput, Usage};

fn times(rate: &Measure, tokens: u64) -> Result<Measure, BudgetRefusal> {
    let count = i64::try_from(tokens).map_err(|_| BudgetRefusal::Arithmetic)?;
    rate.scaled(&Decimal::from_i64(count))
        .map_err(|_| BudgetRefusal::Arithmetic)
}

fn sum(
    parts: impl IntoIterator<Item = Result<Measure, BudgetRefusal>>,
) -> Result<Measure, BudgetRefusal> {
    let mut total: Option<Measure> = None;
    for part in parts {
        let part = part?;
        total = Some(match total {
            None => part,
            Some(have) => have
                .checked_add(&part)
                .map_err(|_| BudgetRefusal::CurrencyMismatch)?,
        });
    }
    total.ok_or(BudgetRefusal::PriceMissing)
}

/// The dearest of the rates that can apply to an input token (input, cache write, cache read).
///
/// A price that names a cache READ rate but no cache WRITE rate is half-priced: a provider that caches may bill the write above
/// every rate named, so a reservation could under-reserve. That is `PriceMissing` (the turn stops before sending, fail closed).
/// A price with no cache rate at all says the model bills no cache separately.
fn dearest(price: &Price) -> Result<&Measure, BudgetRefusal> {
    if price.cache_read_token().is_some() != price.cache_write_token().is_some() {
        return Err(BudgetRefusal::PriceMissing);
    }
    let mut best = price.input_token();
    for rate in [price.cache_write_token(), price.cache_read_token()]
        .into_iter()
        .flatten()
    {
        if best
            .compare(rate)
            .map_err(|_| BudgetRefusal::CurrencyMismatch)?
            == std::cmp::Ordering::Less
        {
            best = rate;
        }
    }
    if !best.is_money() {
        return Err(BudgetRefusal::CurrencyMismatch);
    }
    Ok(best)
}

/// The money to hold before the turn: the input estimate (the model's context size when the session gave none) at the dearest rate,
/// plus the largest output (the smaller of the budget and the model) at the output rate.
///
/// # Errors
/// `PriceMissing`, `CurrencyMismatch`, `Arithmetic`.
pub fn reservation_amount(ask: &TurnAsk) -> Result<Measure, BudgetRefusal> {
    let price = ask.model().price().ok_or(BudgetRefusal::PriceMissing)?;
    let input = ask.input_estimate().unwrap_or(ask.model().context_tokens());
    let output = ask
        .budget()
        .max_output_tokens()
        .min(ask.model().max_output_tokens());
    sum([
        times(dearest(price)?, input),
        times(price.output_token(), output),
    ])
}

/// The cost of a turn from its final usage; `None` = it cannot be told (a count missing, the cache count unclear, a rate missing):
/// the caller settles at the reservation.
#[must_use]
pub fn settled_cost(price: &Price, usage: &Usage) -> Option<Measure> {
    let t = usage.reported()?;
    let (input, output) = (t.input()?, t.output()?);
    let (read, write) = (t.cache_read()?, t.cache_write()?);
    let billed_input = match t.cached_in_input() {
        CachedInInput::Excluded => input,
        CachedInInput::Included => input.checked_sub(read)?,
        _ => return None,
    };
    let cached = |tokens: u64, rate: Option<&Measure>| match (tokens, rate) {
        (0, _) => Some(Ok(None)),
        (_, Some(rate)) => Some(times(rate, tokens).map(Some)),
        (_, None) => None,
    };
    let mut parts = vec![
        times(price.input_token(), billed_input),
        times(price.output_token(), output),
    ];
    for extra in [
        cached(read, price.cache_read_token())?,
        cached(write, price.cache_write_token())?,
    ] {
        match extra {
            Ok(Some(part)) => parts.push(Ok(part)),
            Ok(None) => {}
            Err(_) => return None,
        }
    }
    sum(parts).ok()
}
