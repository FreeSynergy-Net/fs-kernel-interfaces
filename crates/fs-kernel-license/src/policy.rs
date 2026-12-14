//! A policy: permissions and prohibitions.
//!
//! Pattern: Value Object - the ODRL subset: what is permitted (with duties), what is prohibited, each by an action word.

use fs_kernel_decision::{Pending, Ruling};

use crate::{Action, Denial, Duty, Permission, Rule, UseContext};

/// Pattern: Value Object - the ODRL subset of a license: permissions (each with its duties and constraints) and
/// prohibitions. An action neither permitted nor prohibited is not allowed. The empty policy allows nothing.
#[derive(Clone, Debug, Default)]
pub struct Policy {
    permissions: Vec<Permission>,
    prohibitions: Vec<Rule>,
}

impl Policy {
    /// The policy that allows nothing.
    #[must_use]
    pub fn nothing() -> Self {
        Self::default()
    }

    /// The same policy, with one more permission.
    #[must_use]
    pub fn permit(mut self, permission: Permission) -> Self {
        self.permissions.push(permission);
        self
    }

    /// The same policy, with one more prohibition.
    #[must_use]
    pub fn prohibit(mut self, rule: Rule) -> Self {
        self.prohibitions.push(rule);
        self
    }

    /// The permissions.
    #[must_use]
    pub fn permissions(&self) -> &[Permission] {
        &self.permissions
    }

    /// The prohibitions.
    #[must_use]
    pub fn prohibitions(&self) -> &[Rule] {
        &self.prohibitions
    }

    /// Both policies applying (an SPDX `AND`, or sources joined into one export): an action is permitted only if both
    /// permit it, under the constraints and with the duties of both; a prohibition of either stays.
    #[must_use]
    pub fn both(&self, other: &Self) -> Self {
        let mut permissions = Vec::new();
        for mine in &self.permissions {
            for theirs in &other.permissions {
                if mine.rule().action() == theirs.rule().action() {
                    permissions.push(mine.and(theirs));
                }
            }
        }
        let mut prohibitions = self.prohibitions.clone();
        prohibitions.extend(other.prohibitions.iter().cloned());
        Self {
            permissions,
            prohibitions,
        }
    }

    /// Every duty any permission of `action` attaches, whatever its constraints (stricter than any one answer).
    #[must_use]
    pub fn duties_of(&self, action: &Action) -> Vec<Duty> {
        let mut duties: Vec<Duty> = self
            .permissions
            .iter()
            .filter(|p| p.rule().action() == action)
            .flat_map(|p| p.duties().iter().cloned())
            .collect();
        duties.sort();
        duties.dedup();
        duties
    }

    /// Whether `action` is allowed around `around`, and with which duties. A prohibition that applies wins; a prohibition
    /// or permission that cannot answer yet makes the whole answer a not-yet, never a yes.
    pub fn grants(&self, action: &Action, around: &UseContext) -> Ruling<Vec<Duty>, Denial> {
        let mut waiting: Option<Pending> = None;
        let mut wait = |pending: Pending| {
            waiting = Some(match waiting.take() {
                Some(before) => before.and(pending),
                None => pending,
            });
        };
        for prohibition in self.prohibitions.iter().filter(|r| r.action() == action) {
            match prohibition.applies(around) {
                Ruling::Yes(()) => return Ruling::No(Denial::Prohibited),
                Ruling::NotYet(pending) => wait(pending),
                Ruling::No(_) | Ruling::Nothing => {}
            }
        }
        let mut duties: Vec<Duty> = Vec::new();
        let mut allowed = false;
        for permission in self
            .permissions
            .iter()
            .filter(|p| p.rule().action() == action)
        {
            match permission.rule().applies(around) {
                Ruling::Yes(()) => {
                    allowed = true;
                    duties.extend(permission.duties().iter().cloned());
                }
                Ruling::NotYet(pending) => wait(pending),
                Ruling::No(_) | Ruling::Nothing => {}
            }
        }
        if let Some(pending) = waiting {
            return Ruling::NotYet(pending);
        }
        if !allowed {
            return Ruling::No(Denial::NotPermitted);
        }
        duties.sort();
        duties.dedup();
        Ruling::Yes(duties)
    }
}
