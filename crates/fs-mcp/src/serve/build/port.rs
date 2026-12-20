//! What the build module offers to the tools.
//!
//! Pattern: Adapter (port) – the build module implements [`BuildPort`]; the tools know only these value objects.

use std::fmt;
use std::time::Duration;

/// One run in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSummary {
    /// The run id.
    pub run: String,
    /// waiting, running, done, failed or refused.
    pub state: String,
    /// check, clippy or build.
    pub what: String,
    /// The repo folder name.
    pub repo: String,
    /// Who asked.
    pub asked_by: String,
    /// Errors in the result.
    pub errors: u64,
    /// Warnings in the result.
    pub warnings: u64,
}

/// The answer for one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunReport {
    /// The summary.
    pub summary: RunSummary,
    /// The run is over (a result exists).
    pub over: bool,
    /// The whole sorted answer as text (counts first, errors, warnings).
    pub answer: String,
}

/// Why the port could not do it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortError {
    /// The request was refused with a reason a person can read.
    Refused(String),
    /// No such run.
    UnknownRun,
    /// The queue failed.
    Failed(String),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(why) => write!(f, "refused: {why}"),
            Self::UnknownRun => f.write_str("no such run"),
            Self::Failed(why) => write!(f, "the queue failed: {why}"),
        }
    }
}

impl std::error::Error for PortError {}

/// The build queue as the tools see it.
pub trait BuildPort {
    /// Put a run into the queue; returns at once.
    ///
    /// # Errors
    /// [`PortError`] when it is refused or the queue fails.
    fn ask(
        &self,
        repo: &str,
        what: &str,
        packages: &[String],
        asked_by: &str,
        priority: u8,
    ) -> Result<RunSummary, PortError>;
    /// The result of a run; waits up to `wait` for it to end (the queue is driven meanwhile).
    ///
    /// # Errors
    /// [`PortError`] when the run is unknown or the queue fails.
    fn result(&self, run: &str, wait: Duration) -> Result<RunReport, PortError>;
    /// All runs, oldest first.
    ///
    /// # Errors
    /// [`PortError`] when the queue fails.
    fn list(&self) -> Result<Vec<RunSummary>, PortError>;
}
