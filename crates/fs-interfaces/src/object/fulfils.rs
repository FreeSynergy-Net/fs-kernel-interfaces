//! A decision seen as a condition.
//!
//! Pattern: Adapter - the reverse of [`Judged`](super::Judged): any rule about a [`ConditionAsk`] becomes a leaf, so that a
//! [`ConditionMaker`](super::ConditionMaker) can name it in a stored description.

use fs_kernel_decision::DecideAsync;
use fs_kernel_types::Utc;

use super::{Answering, Condition, ConditionAsk, Dispatch};

/// Pattern: Adapter - a decision seen as a [`Condition`]: its [`answer`](fs_kernel_decision::Ruling::answer).
///
/// Only a yes is `Yes`; a rule with no say and a not-yet are `Open`, which every gate counts as no. A synchronous rule
/// is given as [`Ready(rule)`](fs_kernel_decision::Ready).
#[derive(Clone, Copy, Debug)]
pub struct Fulfils<D: ?Sized>(pub D);

impl<D> Condition for Fulfils<D>
where
    D: for<'x> DecideAsync<ConditionAsk<'x>> + ?Sized,
{
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Answering<'a> {
        Box::pin(async move {
            let ask = ConditionAsk::new(bus, at);
            self.0.decide_async(&ask).await.answer()
        })
    }
}
