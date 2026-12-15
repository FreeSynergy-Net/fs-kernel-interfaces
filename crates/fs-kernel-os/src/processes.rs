//! Starting programs and asking whether a package runs.
//!
//! Pattern: Strategy - one way per OS to start a trusted program as the person of the session and to read the process
//! list. Starts only trusted programs, only as the person, never as root.

use std::path::PathBuf;

use fs_kernel_interfaces::module::Refusal;

use crate::{Ended, SessionPerson, TrustedProgram};

/// Pattern: Value Object - the process number of a started program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProcessId(pub u32);

/// Pattern: Value Object - a program that was started: its process and the person it runs as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    process: ProcessId,
    person: SessionPerson,
}

impl Started {
    /// The program `process`, running as `person`.
    #[must_use]
    pub fn new(process: ProcessId, person: SessionPerson) -> Self {
        Self { process, person }
    }

    /// Its process.
    #[must_use]
    pub fn process(&self) -> ProcessId {
        self.process
    }

    /// The person it runs as.
    #[must_use]
    pub fn person(&self) -> &SessionPerson {
        &self.person
    }
}

/// Pattern: Value Object - the files of one package, as the package system lists them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackageFiles(Vec<PathBuf>);

impl PackageFiles {
    /// The files `paths`.
    #[must_use]
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self(paths)
    }

    /// The files.
    #[must_use]
    pub fn paths(&self) -> &[PathBuf] {
        &self.0
    }
}

/// Pattern: Value Object - whether a package runs. `Unknown` counts as yes, as `package.running` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Running {
    /// A process of the package runs.
    Yes,
    /// None does.
    No,
    /// The process list could not be read.
    Unknown,
}

impl Running {
    /// Whether a module must act as if the package runs (`Yes` and `Unknown`).
    #[must_use]
    pub fn counts_as_yes(self) -> bool {
        self != Self::No
    }
}

/// Pattern: Strategy - starts and stops programs, and reads the process list.
pub trait Processes: Send + Sync {
    /// Starts `program` as `person`, never as root.
    ///
    /// # Errors
    /// It could not be started: nothing runs.
    fn start(&self, program: &TrustedProgram, person: &SessionPerson) -> Result<Started, Refusal>;

    /// Whether a process of the package with these `files` runs.
    fn running(&self, files: &PackageFiles) -> Running;

    /// Stops what was started.
    ///
    /// # Errors
    /// It could not be stopped.
    fn stop(&self, started: &Started) -> Result<Ended, Refusal>;
}
