//! Pattern: Template Method – a fixed list of rows, each checked against the object under test: here the rows of
//! [`Offers`](crate::software::Offers).

#[cfg(feature = "link")]
mod codec;
#[cfg(feature = "link")]
mod link;
#[cfg(feature = "link")]
pub use codec::run_offer_codec;
#[cfg(feature = "link")]
pub use link::run_offer_link;

use super::Report;
use crate::software::{OfferRef, OfferRefusal, Offers};

/// The rules for one [`Offers`] object. `held`: questions it must answer (none for an object without a catalog);
/// `absent`: questions it must refuse - an unknown package, a held package demanded from a source without it.
/// Run it on the executor the object needs.
pub async fn run_offers(offers: &dyn Offers, held: &[OfferRef], absent: &[OfferRef]) -> Report {
    let mut report = Report::default();
    for asked in held {
        match offers.offer(asked).await {
            Ok(first) => {
                report.ensure(asked.accepts(&first), "offer: the answer is what was asked");
                report.ensure(
                    offers.offer(asked).await.as_ref() == Ok(&first),
                    "offer: unchanged catalog, same answer",
                );
            }
            Err(_) => report.ensure(false, "offer: a held package is answered"),
        }
    }
    for asked in absent {
        let answer = offers.offer(asked).await;
        report.ensure(
            answer.is_err_and(|no| !matches!(no, OfferRefusal::Broken(_))),
            "offer: what is not held is refused, and not as broken",
        );
    }
    report
}
