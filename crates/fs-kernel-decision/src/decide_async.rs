//! The rule that has to read first.
//!
//! Pattern: Specification (asynchronous kind).

use std::future::Future;
use std::pin::Pin;

use crate::{Ruling, Why};

/// The ruling that is on its way: a boxed local future (no `Send`, no runtime), never an error.
pub type Deciding<'a, Y, N> = Pin<Box<dyn Future<Output = Ruling<Y, N>> + 'a>>;

/// Pattern: Specification (asynchronous kind) - a rule that must READ facts first (through whatever `G` gives it).
///
/// A [`Decide`](crate::Decide) is not one of these by itself: where an asynchronous rule is wanted it is written
/// [`Ready(rule)`](crate::Ready).
pub trait DecideAsync<G: ?Sized>: Send + Sync {
    /// What a yes carries: the result object.
    type Yes;
    /// Why a no: a reason object, never a sentence.
    type No: Why;

    /// The ruling about `given`, once the facts are read.
    fn decide_async<'a>(&'a self, given: &'a G) -> Deciding<'a, Self::Yes, Self::No>;
}
