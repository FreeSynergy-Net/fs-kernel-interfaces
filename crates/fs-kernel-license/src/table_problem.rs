//! What the table of known licenses reports: where a row was read, and why a file did not read.
//!
//! Pattern: Value Object - a named problem, never a sentence.

use std::fmt;

/// Where a row's license text was read, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSource {
    pub(crate) source: String,
    pub(crate) read_on: String,
}

impl RowSource {
    /// The address of the legal text (`https://...`), or `own: ...` for a row that is our own rule.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The day the text was read, `YYYY-MM-DD`.
    #[must_use]
    pub fn read_on(&self) -> &str {
        &self.read_on
    }
}

/// What is wrong with the table file. Named, never a sentence; `row` counts from 1 where a row is meant.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableProblem {
    /// The file is not TOML.
    Syntax,
    /// There is no list of `[[license]]` rows.
    NoRows,
    /// A row has a column that no row may have.
    UnknownColumn {
        /// The row, from 1.
        row: usize,
    },
    /// A row does not state one of the columns.
    MissingColumn {
        /// The row, from 1.
        row: usize,
    },
    /// A column has the wrong kind of value (a flag must be true or false, the texts must be text).
    WrongValue {
        /// The row, from 1.
        row: usize,
    },
    /// The id is not ONE SPDX license (with at most one exception).
    BadId {
        /// The row, from 1.
        row: usize,
    },
    /// The source is neither an `https://` address nor an `own:` note, or the day is not `YYYY-MM-DD`.
    BadSource {
        /// The row, from 1.
        row: usize,
    },
    /// Two rows have the same id.
    Duplicate {
        /// The second row, from 1.
        row: usize,
    },
}

impl fmt::Display for TableProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax => f.write_str("known-licenses: syntax"),
            Self::NoRows => f.write_str("known-licenses: no rows"),
            Self::UnknownColumn { row } => write!(f, "known-licenses: unknown column in row {row}"),
            Self::MissingColumn { row } => write!(f, "known-licenses: missing column in row {row}"),
            Self::WrongValue { row } => write!(f, "known-licenses: wrong value in row {row}"),
            Self::BadId { row } => write!(f, "known-licenses: bad id in row {row}"),
            Self::BadSource { row } => write!(f, "known-licenses: bad source or day in row {row}"),
            Self::Duplicate { row } => write!(f, "known-licenses: duplicate id in row {row}"),
        }
    }
}

impl std::error::Error for TableProblem {}
