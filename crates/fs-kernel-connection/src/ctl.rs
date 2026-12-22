//! The control of one fetch.
//!
//! Pattern: Value Object (Parameter Object) - what the caller hands the fetch besides the entry and the parameters.

use fs_kernel_types::Utc;

use crate::{ByteCap, LimiterHint, TimeCap};

/// Pattern: Parameter Object - the control of one call: the instant (time arrives only through here: this crate reads no clock), the
/// caps the caller wants (they can only tighten the entry's sheet, never lift it) and what the limiter said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ctl {
    now: Utc,
    size_cap: ByteCap,
    time_cap: TimeCap,
    limiter: LimiterHint,
}

impl Ctl {
    /// A control at `now` with the given caps, the limiter admitting.
    #[must_use]
    pub fn new(now: Utc, size_cap: ByteCap, time_cap: TimeCap) -> Self {
        Self {
            now,
            size_cap,
            time_cap,
            limiter: LimiterHint::Admit,
        }
    }

    /// The same control with the limiter's decision.
    #[must_use]
    pub fn limited_by(mut self, limiter: LimiterHint) -> Self {
        self.limiter = limiter;
        self
    }

    /// The same control at another instant.
    #[must_use]
    pub fn at(mut self, now: Utc) -> Self {
        self.now = now;
        self
    }

    /// The instant of the call.
    #[must_use]
    pub fn now(&self) -> Utc {
        self.now
    }

    /// The size cap the caller wants.
    #[must_use]
    pub fn size_cap(&self) -> ByteCap {
        self.size_cap
    }

    /// The time cap the caller wants.
    #[must_use]
    pub fn time_cap(&self) -> TimeCap {
        self.time_cap
    }

    /// What the limiter said.
    #[must_use]
    pub fn limiter(&self) -> LimiterHint {
        self.limiter
    }
}
