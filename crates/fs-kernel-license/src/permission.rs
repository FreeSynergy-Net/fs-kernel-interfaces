//! A permission: a rule and its duties.
//!
//! Pattern: Value Object - a rule that allows, with what comes with it.

use crate::{Duty, Rule};

/// Pattern: Value Object - an ODRL permission: a [`Rule`] and the [`Duty`]s that come with every yes it gives.
#[derive(Clone, Debug)]
pub struct Permission {
    rule: Rule,
    duties: Vec<Duty>,
}

impl Permission {
    /// The permission of `rule`, with no duty.
    #[must_use]
    pub fn of(rule: Rule) -> Self {
        Self {
            rule,
            duties: Vec::new(),
        }
    }

    /// The same permission, with one more duty (each duty once, in order).
    #[must_use]
    pub fn with_duty(mut self, duty: Duty) -> Self {
        self.duties.push(duty);
        self.duties.sort();
        self.duties.dedup();
        self
    }

    /// The rule.
    #[must_use]
    pub fn rule(&self) -> &Rule {
        &self.rule
    }

    /// The duties, sorted, each once.
    #[must_use]
    pub fn duties(&self) -> &[Duty] {
        &self.duties
    }

    /// Both permissions (same action) applying: the constraints and the duties of both.
    #[must_use]
    pub(crate) fn and(&self, other: &Self) -> Self {
        let mut both = Self::of(self.rule.and(&other.rule));
        for duty in self.duties.iter().chain(&other.duties) {
            both = both.with_duty(duty.clone());
        }
        both
    }
}
