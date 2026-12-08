//! Pattern: Role Interface + Null Object – the part of the software catalog an installer needs ([`Offers`]), and the
//! object for "there is no way to a catalog" ([`NoCatalog`]). Deviation: none.

use std::future::Future;
use std::pin::Pin;

use super::{OfferRef, Offered, TreeProblem};

/// The answer of [`Offers`]: a boxed local future (not `Send`, like the replies of the link standard: modules run in
/// a `LocalSet`).
pub type OfferReply<'a> = Pin<Box<dyn Future<Output = Result<Offered, OfferRefusal>> + 'a>>;

/// Why no offer is given. Every case means: nothing is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OfferRefusal {
    /// No enabled source (or not the demanded one) holds the package.
    Unknown,
    /// The catalog has no accepted file to answer from yet.
    NotRead,
    /// There is no way to the catalog, or the way refused.
    Unreachable,
    /// An answer came and is not an offer.
    Broken(TreeProblem),
}

/// Pattern: Role Interface - The part of the software catalog an installer needs. Read again at every call: an
/// implementor keeps no answer of its own, so what is installed is compared with what the catalog says NOW.
pub trait Offers {
    /// The offer that is asked.
    ///
    /// # Errors
    /// [`OfferRefusal`].
    fn offer<'a>(&'a self, asked: &'a OfferRef) -> OfferReply<'a>;
}

/// Pattern: Null Object - No way to a catalog; every offer is refused [`OfferRefusal::Unreachable`].
#[derive(Debug, Clone, Copy, Default)]
pub struct NoCatalog;

impl Offers for NoCatalog {
    fn offer<'a>(&'a self, _: &'a OfferRef) -> OfferReply<'a> {
        Box::pin(std::future::ready(Err(OfferRefusal::Unreachable)))
    }
}
