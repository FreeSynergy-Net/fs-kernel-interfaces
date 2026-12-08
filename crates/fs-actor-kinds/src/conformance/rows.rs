//! One broken row and the list that collects them.
//!
//! Pattern: Collecting Parameter - every row adds its faults to one list.

/// Pattern: Value Object - one broken row.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fault {
    /// The row.
    pub rule: &'static str,
    /// What broke it.
    pub about: String,
}

#[derive(Default)]
pub(super) struct Rows(pub(super) Vec<Fault>);

impl Rows {
    pub(super) fn check(&mut self, holds: bool, rule: &'static str, about: &dyn std::fmt::Display) {
        if !holds {
            self.0.push(Fault {
                rule,
                about: about.to_string(),
            });
        }
    }
}
