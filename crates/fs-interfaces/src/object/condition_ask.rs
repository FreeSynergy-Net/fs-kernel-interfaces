//! What a condition is asked with, as one object.
//!
//! Pattern: Parameter Object - the two things [`Condition::fulfilled`](super::Condition::fulfilled) takes, so that a
//! condition has an input `G` of the decision standard. Not [`Asked`](super::Asked): that is the step of a permit, which
//! has no link and no time.

use fs_kernel_types::Utc;

use super::Dispatch;

/// Pattern: Parameter Object - the link a rule reads its facts through, and the time it is asked for.
#[derive(Clone, Copy)]
pub struct ConditionAsk<'a> {
    bus: &'a dyn Dispatch,
    at: Utc,
}

impl<'a> ConditionAsk<'a> {
    /// Asked through `bus`, about the time `at`.
    #[must_use]
    pub fn new(bus: &'a dyn Dispatch, at: Utc) -> Self {
        Self { bus, at }
    }

    /// The link to read through.
    #[must_use]
    pub fn bus(&self) -> &'a dyn Dispatch {
        self.bus
    }

    /// The time asked for.
    #[must_use]
    pub fn at(&self) -> Utc {
        self.at
    }
}
