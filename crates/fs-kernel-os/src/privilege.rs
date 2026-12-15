//! Elevating one program.
//!
//! Pattern: Strategy - one way to ask the person for more rights (polkit/pkexec on Linux, UAC `runas` on Windows,
//! Authorization Services on macOS later). Floor: ONE command per ask, the person is asked EVERY time, nothing is cached,
//! never silent.

use std::ffi::OsString;

use fs_kernel_interfaces::module::Refusal;

use crate::TrustedProgram;

/// Pattern: Value Object - what one run of a program ended with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// It ran and succeeded.
    Succeeded,
    /// It ran and failed.
    Failed,
}

/// Pattern: Value Object - ONE program to run with more rights: a [`TrustedProgram`] and its arguments. It can only be built
/// from a program `Places` proved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElevatedRun {
    program: TrustedProgram,
    arguments: Vec<OsString>,
}

impl ElevatedRun {
    /// The run of `program` with `arguments`.
    #[must_use]
    pub fn new(program: TrustedProgram, arguments: Vec<OsString>) -> Self {
        Self { program, arguments }
    }

    /// The program.
    #[must_use]
    pub fn program(&self) -> &TrustedProgram {
        &self.program
    }

    /// Its arguments.
    #[must_use]
    pub fn arguments(&self) -> &[OsString] {
        &self.arguments
    }
}

/// Pattern: Strategy - asks the person, then runs ONE command with more rights.
pub trait Privilege: Send + Sync {
    /// Asks the person and, if they agree, runs `run` once. The person is asked EVERY time: nothing is cached and nothing
    /// runs without the answer.
    ///
    /// # Errors
    /// The person refused, or could not be asked: nothing ran.
    fn ask(&self, run: &ElevatedRun) -> Result<Ended, Refusal>;
}
