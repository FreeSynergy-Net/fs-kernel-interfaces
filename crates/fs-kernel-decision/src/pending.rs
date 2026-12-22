//! Why a decision has not answered yet.
//!
//! Pattern: Value Object - parse, don't validate: an empty not-yet cannot be built.

use fs_kernel_types::Utc;

use crate::Needed;

/// Pattern: Value Object - why not yet: a time to ask again, things that are missing, or both; never neither.
///
/// The decision keeps nothing: the caller that owns the waiting turns this into a trigger (a timer, a watch) and asks
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    until: Option<Utc>,
    /// Sorted, each once: two merges in either order are equal.
    missing: Vec<Needed>,
}

impl Pending {
    /// Ask again at `at`.
    #[must_use]
    pub fn until(at: Utc) -> Self {
        Self {
            until: Some(at),
            missing: Vec::new(),
        }
    }

    /// Ask again when `what` exists or has changed.
    #[must_use]
    pub fn missing(what: Needed) -> Self {
        Self {
            until: None,
            missing: vec![what],
        }
    }

    /// Both together: the earliest time, and everything either one misses.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.until = self.until.into_iter().chain(other.until).min();
        self.missing.extend(other.missing);
        self.missing.sort();
        self.missing.dedup();
        self
    }

    /// What to wake on: the time, if there is one, and the missing things.
    #[must_use]
    pub fn wake(&self) -> (Option<Utc>, &[Needed]) {
        (self.until, &self.missing)
    }
}
