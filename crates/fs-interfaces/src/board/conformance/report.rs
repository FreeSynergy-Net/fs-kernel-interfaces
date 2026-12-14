//! The result of a run.
//!
//! Pattern: Value Object (the failed rules and how many checks ran; never dropped: `#[must_use]`).

/// The failed rules of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
#[must_use]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

impl Report {
    /// Conformant: nothing failed, and something ran.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty() && self.checked > 0
    }

    pub(super) fn ensure(&mut self, ok: bool, rule: &str) {
        self.checked += 1;
        if !ok {
            self.failures.push(rule.to_owned());
        }
    }
}
