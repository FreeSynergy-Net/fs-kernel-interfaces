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

/// Pattern: Value Object - how an elevation ended: the run ended, or it never started. Nothing that never started is a failed
/// run. Each of `Cancelled`, `NotAsked` and `Blocked` gets its own text name by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElevationEnd {
    /// The person agreed and the run ended with this outcome.
    Ran(Ended),
    /// The person said no (refused or closed the dialog): nothing ran.
    Cancelled,
    /// No dialog could be shown (no agent, session or seat), so the person was never asked: nothing ran.
    NotAsked,
    /// Refused for a reason that is not the person (policy, internal failure): nothing ran.
    Blocked,
}

/// Pattern: Value Object (state, observable) - what an elevation is waiting for right now. A closed set with ONE reader, the
/// host.
///
/// Intended use (the host maps the stage to a text NAME; this crate holds no text): `Asking` is
/// `installer-status-waiting-password`, `Running` is `installer-status-running`, `Ended(Cancelled)` is
/// `installer-status-password-cancelled`; `NotAsked` and `Blocked` each get their own text name by the host. The stages arrive in order, each at most once: `Asking`, then (only if the person
/// agreed) `Running`, then `Ended`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElevationStage {
    /// The system password dialog is (about to be) shown; the person is being waited for. Reported BEFORE the run starts.
    Asking,
    /// The person agreed; the command runs.
    Running,
    /// Over: the run ended, or the person cancelled and nothing ran.
    Ended(ElevationEnd),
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

    /// Like [`ask`](Self::ask), and tells `observe` each [`ElevationStage`] as it is reached, so a host can show what the person
    /// is waiting for while the dialog is open.
    ///
    /// # Guarantees
    /// An implementation that can see its dialog reports `Asking` before the dialog (before the run can start), `Running` once
    /// the person agreed and `Ended` last, each at most once; a dialog the person refused or closed ends with
    /// `Ended(Cancelled)`, never `Ran(Failed)`, and the run never starts; no dialog possible is only `Ended(NotAsked)`, a
    /// refusal for another reason only `Ended(Blocked)`. The default cannot see the dialog or why `ask` failed: it reports no
    /// `Asking`, and after `ask` returns it reports `Running` then `Ended(Ran(..))`, or only `Ended(Blocked)` on an `Err`; it
    /// never claims `Cancelled`, because the person may never have said no. A real implementation overrides this.
    ///
    /// # Errors
    /// As [`ask`](Self::ask).
    fn ask_observed(
        &self,
        run: &ElevatedRun,
        observe: &mut dyn FnMut(ElevationStage),
    ) -> Result<Ended, Refusal> {
        let answer = self.ask(run);
        match &answer {
            Ok(ended) => {
                observe(ElevationStage::Running);
                observe(ElevationStage::Ended(ElevationEnd::Ran(*ended)));
            }
            Err(_) => observe(ElevationStage::Ended(ElevationEnd::Blocked)),
        }
        answer
    }
}
