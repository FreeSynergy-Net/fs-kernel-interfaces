//! Pattern: Collecting Parameter - what a run found: failed, skipped by name, or passed. Three answers, never mixed.

use std::collections::BTreeSet;
use std::fmt;

use super::check::PROOF_ROWS;
use super::fixture::LinkMode;

/// Why the row "both link modes" was not run: the one skip there is.
pub const NO_SOCKET: &str = "not run: no socket world, comes with OE-2";

/// One thing a row did not get.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofFailure {
    /// The row, one of [`PROOF_ROWS`].
    pub row: &'static str,
    /// The link mode it ran in.
    pub mode: Option<LinkMode>,
    /// What did not hold.
    pub what: &'static str,
}

/// A row that did NOT run: neither passed nor failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProofSkip {
    /// The row, one of [`PROOF_ROWS`].
    pub row: &'static str,
    /// Why, as text for a person.
    pub why: &'static str,
}

/// What a run of [`run_proofs`](super::run_proofs) found. `Display` writes one line per row.
#[derive(Debug, Default)]
pub struct ProofReport {
    /// What failed; empty = no row that RAN was broken. Look at [`Self::skipped`] too.
    pub failures: Vec<ProofFailure>,
    /// What did not run. A caller asserts it is exactly what it expects (empty with a socket world).
    pub skipped: Vec<ProofSkip>,
    /// How many checks ran.
    pub checked: usize,
}

impl ProofReport {
    /// The names of the rows with a failure.
    #[must_use]
    pub fn failed_rows(&self) -> BTreeSet<&'static str> {
        self.failures.iter().map(|f| f.row).collect()
    }

    /// The names of the rows that ran and kept everything: a skipped row is not among them.
    #[must_use]
    pub fn passed_rows(&self) -> BTreeSet<&'static str> {
        let failed = self.failed_rows();
        PROOF_ROWS
            .iter()
            .copied()
            .filter(|row| !failed.contains(row) && self.skip_of(row).is_none())
            .collect()
    }

    fn skip_of(&self, row: &str) -> Option<&ProofSkip> {
        self.skipped.iter().find(|s| s.row == row)
    }
}

impl fmt::Display for ProofReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let failed = self.failed_rows();
        for row in PROOF_ROWS {
            if failed.contains(row) {
                writeln!(f, "FAILED   {row}")?;
            } else if let Some(skip) = self.skip_of(row) {
                writeln!(f, "SKIPPED  {row}: {}", skip.why)?;
            } else {
                writeln!(f, "passed   {row}")?;
            }
        }
        Ok(())
    }
}
