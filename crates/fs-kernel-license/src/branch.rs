//! One way to satisfy a license expression.
//!
//! Pattern: Value Object - the licenses that all apply together in one alternative, and their joint policy.

use crate::{KnownPolicies, LicenseKey, Policy};

/// Pattern: Value Object - one alternative of an expression (the licenses of an `AND`, sorted) and the policy they give
/// together. A license with no row in the table gives the policy that allows nothing, so the alternative allows nothing.
#[derive(Clone, Debug)]
pub(crate) struct Branch {
    leaves: Vec<LicenseKey>,
    policy: Policy,
}

impl Branch {
    pub(crate) fn build(leaves: Vec<LicenseKey>, known: &dyn KnownPolicies) -> Self {
        let mut rows = leaves.iter().map(|key| row(key, known));
        let first = rows.next().unwrap_or_else(Policy::nothing);
        let policy = rows.fold(first, |so_far, next| so_far.both(&next));
        Self { leaves, policy }
    }

    pub(crate) fn with_policy(leaves: Vec<LicenseKey>, policy: Policy) -> Self {
        Self { leaves, policy }
    }

    pub(crate) fn leaves(&self) -> &[LicenseKey] {
        &self.leaves
    }

    pub(crate) fn policy(&self) -> &Policy {
        &self.policy
    }

    /// Both alternatives applying: all licenses of both, the joint policy.
    pub(crate) fn and(&self, other: &Self) -> Self {
        let mut leaves = self.leaves.clone();
        leaves.extend(other.leaves.iter().cloned());
        leaves.sort();
        leaves.dedup();
        Self {
            leaves,
            policy: self.policy.both(&other.policy),
        }
    }
}

/// The row of one license: its own, else that of the license without its exception, else nothing.
fn row(key: &LicenseKey, known: &dyn KnownPolicies) -> Policy {
    known
        .policy(key)
        .or_else(|| key.without_exception().and_then(|base| known.policy(&base)))
        .unwrap_or_else(Policy::nothing)
}
