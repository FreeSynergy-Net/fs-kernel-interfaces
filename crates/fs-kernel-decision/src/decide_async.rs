//! The rule that has to read first.
//!
//! Pattern: Specification (asynchronous kind), with an Adapter from the synchronous kind (the blanket impl).

use std::future::Future;
use std::pin::Pin;

use crate::{Decide, Ruling, Why};

/// The ruling that is on its way: a boxed local future (no `Send`, no runtime), never an error.
pub type Deciding<'a, Y, N> = Pin<Box<dyn Future<Output = Ruling<Y, N>> + 'a>>;

/// Pattern: Specification (asynchronous kind) - a rule that must READ facts first (through whatever `G` gives it).
///
/// Every [`Decide`] is one of these (blanket impl, a future that is ready at its first poll); never the other way.
pub trait DecideAsync<G: ?Sized>: Send + Sync {
    /// What a yes carries: the result object.
    type Yes;
    /// Why a no: a reason object, never a sentence.
    type No: Why;

    /// The ruling about `given`, once the facts are read.
    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No>;
}

impl<G: ?Sized, D: Decide<G> + ?Sized> DecideAsync<G> for D {
    type Yes = D::Yes;
    type No = D::No;

    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No> {
        Box::pin(async move { self.decide(given) })
    }
}
