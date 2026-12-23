//! The limits of a run, and what a run has used of them.
//!
//! Pattern: Value Object with a meet (the smaller limit) - counters are named by key, so a new counter is data, not a new field.
//! Deviation: a counter that is not listed has the limit 0 (fail closed): a budget only ever lists what is allowed.

use std::collections::BTreeMap;

/// Counter: commands sent by the run.
pub const STEPS: &str = "steps";
/// Counter: seconds since the run started.
pub const SECONDS: &str = "seconds";
/// Counter: workflows calling workflows; the limit the runner hands to [`Trail::enter`](super::Trail::enter).
pub const DEPTH: &str = "depth";
/// Counter: AI tasks handed out by the run.
pub const AI_TASKS: &str = "ai-tasks";

/// Pattern: Value Object - the limits of a run, by counter. Empty (the `Default`) = nothing is allowed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    limits: BTreeMap<String, u64>,
}

impl Budget {
    /// The limits `limits` (counter, limit). A counter named twice keeps the SMALLER limit.
    #[must_use]
    pub fn of<I, S>(limits: I) -> Self
    where
        I: IntoIterator<Item = (S, u64)>,
        S: Into<String>,
    {
        let mut budget = Self::default();
        for (counter, limit) in limits {
            budget
                .limits
                .entry(counter.into())
                .and_modify(|old| *old = (*old).min(limit))
                .or_insert(limit);
        }
        budget
    }

    /// The limit of `counter`; 0 if it is not listed.
    #[must_use]
    pub fn limit(&self, counter: &str) -> u64 {
        self.limits.get(counter).copied().unwrap_or(0)
    }

    /// The overlap of `self` and `other`: only counters both list, each with the smaller limit.
    #[must_use]
    pub fn meet(&self, other: &Self) -> Self {
        Self {
            limits: self
                .limits
                .iter()
                .filter_map(|(counter, limit)| {
                    let theirs = other.limits.get(counter)?;
                    Some((counter.clone(), (*limit).min(*theirs)))
                })
                .collect(),
        }
    }

    /// Whether `used` is inside the limits: no counter is above its limit. The runner counts a step BEFORE it asks.
    #[must_use]
    pub fn covers(&self, used: &Used) -> bool {
        used.counts
            .iter()
            .all(|(counter, count)| *count <= self.limit(counter))
    }
}

/// Pattern: Value Object - what a run has used so far, by counter. Kept by the receiving end of the link, never sent by the run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    counts: BTreeMap<String, u64>,
}

impl Used {
    /// `by` more of `counter` (never wraps: it stays at the maximum).
    pub fn count(&mut self, counter: &str, by: u64) {
        let count = self.counts.entry(counter.to_owned()).or_insert(0);
        *count = count.saturating_add(by);
    }

    /// How much of `counter` is used.
    #[must_use]
    pub fn of(&self, counter: &str) -> u64 {
        self.counts.get(counter).copied().unwrap_or(0)
    }
}
