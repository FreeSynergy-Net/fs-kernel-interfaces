//! One rule: an action under constraints.
//!
//! Pattern: Value Object - an action and the constraints that all have to hold.

use fs_kernel_decision::{Pending, Ruling};

use crate::{Action, Constraint, Unmet, UseContext};

/// Pattern: Value Object - the ODRL core of a permission or prohibition: one [`Action`] and the constraints that must
/// ALL hold for the rule to apply. No constraint: it always applies.
#[derive(Clone, Debug)]
pub struct Rule {
    action: Action,
    constraints: Vec<Box<dyn Constraint>>,
}

impl Rule {
    /// The rule about `action`, with no constraint.
    #[must_use]
    pub fn on(action: Action) -> Self {
        Self {
            action,
            constraints: Vec::new(),
        }
    }

    /// The same rule, with one more constraint.
    #[must_use]
    pub fn when(mut self, constraint: impl Constraint) -> Self {
        self.constraints.push(Box::new(constraint));
        self
    }

    /// What the rule is about.
    #[must_use]
    pub fn action(&self) -> &Action {
        &self.action
    }

    /// The constraints, all of which must hold.
    #[must_use]
    pub fn constraints(&self) -> &[Box<dyn Constraint>] {
        &self.constraints
    }

    /// This rule and `other` (same action) both applying: every constraint of both.
    #[must_use]
    pub(crate) fn and(&self, other: &Self) -> Self {
        let mut constraints = self.constraints.clone();
        constraints.extend(other.constraints.iter().cloned());
        Self {
            action: self.action.clone(),
            constraints,
        }
    }

    /// Whether the rule applies around `around`: yes when every constraint holds, no when one does not, not-yet (with
    /// everything missing) when none fails but one cannot answer.
    pub fn applies(&self, around: &UseContext) -> Ruling<(), Unmet> {
        let mut waiting: Option<Pending> = None;
        for constraint in &self.constraints {
            match constraint.holds(around) {
                Ruling::No(unmet) => return Ruling::No(unmet),
                Ruling::NotYet(pending) => {
                    waiting = Some(match waiting {
                        Some(before) => before.and(pending),
                        None => pending,
                    });
                }
                Ruling::Yes(()) | Ruling::Nothing => {}
            }
        }
        waiting.map_or(Ruling::Yes(()), Ruling::NotYet)
    }
}
