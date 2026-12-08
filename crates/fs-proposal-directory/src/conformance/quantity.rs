//! The rows of `IntentQuantity`, the fixture and the suite.
//!
//! Pattern: Strategy - each implementor supplies its capability object and its samples behind [`QuantityFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use crate::proposals_v1::{
    BasicValue, Clash, Error, IntentQuantity, Key, Measure, PositionId, Reference,
};

/// The samples. The capacity of `intent` is at least `amount` and `other`, less than twice `amount`, and less than
/// `too_much`; nothing is booked at it when a run begins.
#[derive(Clone, Debug)]
pub struct QuantityCase {
    /// An intent of an open proposal.
    pub intent: Reference,
    /// A quantity that fits once.
    pub amount: Measure,
    /// Another quantity that fits.
    pub other: Measure,
    /// More than there is.
    pub too_much: Measure,
    /// An intent of a proposal that is not open; `None` = this provider has no such thing.
    pub closed: Option<Reference>,
}

/// Pattern: Strategy - one implementor of [`IntentQuantity`], as the kit sees it.
pub trait QuantityFixture {
    /// The capability object.
    fn quantity(&self) -> &dyn IntentQuantity;
    /// The samples.
    fn case(&self) -> &QuantityCase;
}

pub mod rows {
    //! The ids of the rows of [`QuantitySuite`](super::QuantitySuite).
    use fs_conformance::RuleId;
    /// A key nobody booked has no booking and is released with success.
    pub const UNBOOKED: RuleId = RuleId::new("quantity.unbooked");
    /// A booking is read back as booked.
    pub const BOOKS: RuleId = RuleId::new("quantity.books");
    /// The same key and values twice is one booking.
    pub const IDEMPOTENT: RuleId = RuleId::new("quantity.idempotent");
    /// The same key with other values is refused and changes nothing.
    pub const MISMATCH: RuleId = RuleId::new("quantity.hold-mismatch");
    /// More than there is books nothing.
    pub const TOO_MUCH: RuleId = RuleId::new("quantity.too-much");
    /// Bookings count together.
    pub const SUM: RuleId = RuleId::new("quantity.sum");
    /// A released quantity is free again.
    pub const RELEASE: RuleId = RuleId::new("quantity.release-frees");
    /// Nothing is booked at a proposal that is not open.
    pub const CLOSED: RuleId = RuleId::new("quantity.closed");
}
use rows::{BOOKS, CLOSED, IDEMPOTENT, MISMATCH, RELEASE, SUM, TOO_MUCH, UNBOOKED};

/// The key of one row: rows never share a booking.
fn key(row: &str, position: u16) -> Result<Key, Not> {
    Ok(Key {
        offer: Reference::parse(&format!("https://kit.invalid/offers/{row}"))
            .map_err(|_| Not::Broke("kit key"))?,
        position: PositionId::new(position).ok_or(Not::Broke("kit position"))?,
    })
}

/// Books `amount` under `key` and says that it worked.
async fn book(f: &dyn QuantityFixture, key: &Key, amount: &Measure) -> Checked {
    let answer = f.quantity().commit(&f.case().intent, key, amount).await;
    hold(answer.is_ok(), "a quantity that fits is refused")
}

async fn read(f: &dyn QuantityFixture, key: &Key) -> Result<Option<Measure>, Not> {
    let booked = f
        .quantity()
        .booked(key)
        .await
        .map_err(|_| Not::Broke("booked failed"))?;
    Ok(booked.map(|b| b.amount))
}

/// Releases, so the next row finds the intent free.
async fn free(f: &dyn QuantityFixture, key: &Key) -> Checked {
    hold(f.quantity().release(key).await.is_ok(), "release failed")
}

async fn unbooked<F: QuantityFixture>(f: &F) -> Checked {
    let k = key("unbooked", 1)?;
    hold(read(f, &k).await?.is_none(), "a booking out of nothing")?;
    free(f, &k).await
}

async fn books<F: QuantityFixture>(f: &F) -> Checked {
    let k = key("books", 1)?;
    let case = f.case();
    let answer = f.quantity().commit(&case.intent, &k, &case.amount).await;
    let same =
        answer.is_ok_and(|b| b.key == k && b.intent == case.intent && b.amount == case.amount);
    let read_back = read(f, &k).await;
    free(f, &k).await?;
    hold(same, "commit does not answer what was booked")?;
    hold(
        read_back?.as_ref() == Some(&case.amount),
        "the booking is not read back",
    )
}

async fn idempotent<F: QuantityFixture>(f: &F) -> Checked {
    let k = key("idempotent", 1)?;
    book(f, &k, &f.case().amount).await?;
    let second = book(f, &k, &f.case().amount).await;
    free(f, &k).await?;
    second?;
    hold(read(f, &k).await?.is_none(), "one release leaves a booking")
}

async fn mismatch<F: QuantityFixture>(f: &F) -> Checked {
    let k = key("mismatch", 1)?;
    book(f, &k, &f.case().amount).await?;
    let answer = f
        .quantity()
        .commit(&f.case().intent, &k, &f.case().other)
        .await;
    let kept = read(f, &k).await;
    free(f, &k).await?;
    hold(
        matches!(answer, Err(Error::Conflict(Clash::HoldMismatch))),
        "other values under the same key are not HoldMismatch",
    )?;
    hold(
        kept?.as_ref() == Some(&f.case().amount),
        "a refused call changed the booking",
    )
}

/// `answer` must be `NotEnough` and `key` must hold nothing afterwards.
async fn refused_whole(f: &dyn QuantityFixture, key: &Key, amount: &Measure) -> Checked {
    let answer = f.quantity().commit(&f.case().intent, key, amount).await;
    let left = read(f, key).await;
    free(f, key).await?;
    hold(
        matches!(answer, Err(Error::Conflict(Clash::NotEnough { .. }))),
        "more than there is is not NotEnough",
    )?;
    hold(left?.is_none(), "a refused commit booked something")
}

async fn too_much<F: QuantityFixture>(f: &F) -> Checked {
    refused_whole(f, &key("too-much", 1)?, &f.case().too_much).await
}

async fn sum<F: QuantityFixture>(f: &F) -> Checked {
    let first = key("sum", 1)?;
    book(f, &first, &f.case().amount).await?;
    let second = refused_whole(f, &key("sum", 2)?, &f.case().amount).await;
    free(f, &first).await?;
    second
}

async fn release<F: QuantityFixture>(f: &F) -> Checked {
    let (first, second) = (key("release", 1)?, key("release", 2)?);
    book(f, &first, &f.case().amount).await?;
    free(f, &first).await?;
    hold(read(f, &first).await?.is_none(), "a released key is booked")?;
    let again = book(f, &second, &f.case().amount).await;
    free(f, &second).await?;
    again
}

async fn closed<F: QuantityFixture>(f: &F) -> Checked {
    let Some(intent) = &f.case().closed else {
        return Err(Not::Missing(Need::new("quantity.closed-intent")));
    };
    let k = key("closed", 1)?;
    let answer = f.quantity().commit(intent, &k, &f.case().amount).await;
    free(f, &k).await?;
    hold(
        matches!(answer, Err(Error::Conflict(Clash::WrongState))),
        "booked at a proposal that is not open",
    )
}

row!(Unbooked, QuantityFixture, UNBOOKED, unbooked);
row!(Books, QuantityFixture, BOOKS, books);
row!(Idempotent, QuantityFixture, IDEMPOTENT, idempotent);
row!(Mismatch, QuantityFixture, MISMATCH, mismatch);
row!(TooMuch, QuantityFixture, TOO_MUCH, too_much);
row!(Sum, QuantityFixture, SUM, sum);
row!(Release, QuantityFixture, RELEASE, release);
row!(Closed, QuantityFixture, CLOSED, closed);

/// The rows of [`rows`], for every implementor.
#[derive(Clone, Copy, Debug)]
pub struct QuantitySuite;

impl<F: QuantityFixture> Suite<F> for QuantitySuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("intent-quantity")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Unbooked),
            Box::new(Books),
            Box::new(Idempotent),
            Box::new(Mismatch),
            Box::new(TooMuch),
            Box::new(Sum),
            Box::new(Release),
            Box::new(Closed),
        ]
    }
}
