//! The known policies: the data of licenses we have read.
//!
//! Pattern: Repository - the table of known licenses behind a port; the rows are data (LC-2 fills them), never code.

use std::collections::BTreeMap;

use crate::{LicenseKey, Policy};

/// Pattern: Repository (port) - the policy of one known license, if a row exists. A row of `X WITH E` is the FULL policy of X
/// with the exception E (not a delta to add to the row of X; the table must fill it that way); when it is missing the
/// license reads the row of `X` alone (stricter, never wider).
pub trait KnownPolicies {
    /// The policy of the license `key`, if the table has a row for it.
    fn policy(&self, key: &LicenseKey) -> Option<Policy>;
}

/// Pattern: Null Object - no table loaded: no license is known, so a license answers no to everything (the code floor:
/// stricter than any table, never wider).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTable;

impl KnownPolicies for NoTable {
    fn policy(&self, _: &LicenseKey) -> Option<Policy> {
        None
    }
}

/// Pattern: Repository - an in-memory table of rows, filled from data (the licenses of LC-2, or a test's own rows).
#[derive(Clone, Debug, Default)]
pub struct PolicyTable {
    rows: BTreeMap<LicenseKey, Policy>,
}

impl PolicyTable {
    /// The empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same table with a row for `key` (a second row for the same key replaces the first).
    #[must_use]
    pub fn with_row(mut self, key: LicenseKey, policy: Policy) -> Self {
        self.rows.insert(key, policy);
        self
    }
}

impl KnownPolicies for PolicyTable {
    fn policy(&self, key: &LicenseKey) -> Option<Policy> {
        self.rows.get(key).cloned()
    }
}
