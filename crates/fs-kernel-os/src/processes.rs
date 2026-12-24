//! Starting programs and asking whether a package runs.
//!
//! Pattern: Strategy - one way per OS to start a trusted program as the person of the session and to read the process
//! list. Starts only trusted programs, only as the person, never as root.

use std::ffi::OsString;

use crate::{OsRefusal, PackageFiles};

use crate::{Ended, SessionPerson, TrustedProgram};

/// The names of the environment variables a started program gets, and no others (the environment of the caller is cleared; a
/// family adds only a fixed `PATH` of its own). The list is data of the contract, so every family hands over the same set.
pub const START_ENV: &[&str] = &[
    "HOME",
    "USER",
    "LANG",
    "LC_ALL",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "DBUS_SESSION_BUS_ADDRESS",
];

/// Pattern: Value Object - the process number of a started program. For display and logs ONLY: nothing is ever signalled or looked at
/// by this number (it can be reused); the [`ProcessHandle`] of the [`Started`] is the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProcessId(pub u32);

/// Pattern: Proxy - the operating system's handle of ONE started process (a pidfd on Linux, a process handle or a job object on Windows).
/// The family implements it; it is the only way to ask about or end that process, so a number that was reused never gets a signal.
pub trait ProcessHandle: Send + Sync {
    /// Whether the process is still there: `Unknown` when the system cannot say (counts as yes).
    fn alive(&self) -> Running;

    /// Asks the process to end (the request of the system, never a kill by number). A process that is already gone is not an error and
    /// nothing is signalled: `Ok(Ended::Succeeded)`.
    ///
    /// # Errors
    /// The request could not be sent.
    fn stop(&self) -> Result<Ended, OsRefusal>;
}

/// Pattern: Value Object (owns a resource) - a program that was started: the handle of its process and the person it runs as. Not
/// `Clone`: one owner of the handle.
pub struct Started {
    process: ProcessId,
    person: SessionPerson,
    handle: Box<dyn ProcessHandle>,
}

impl Started {
    /// The program `process`, running as `person`, held by `handle`.
    #[must_use]
    pub fn new(process: ProcessId, person: SessionPerson, handle: Box<dyn ProcessHandle>) -> Self {
        Self {
            process,
            person,
            handle,
        }
    }

    /// Its process number, for display only.
    #[must_use]
    pub fn process(&self) -> ProcessId {
        self.process
    }

    /// The person it runs as.
    #[must_use]
    pub fn person(&self) -> &SessionPerson {
        &self.person
    }

    /// Whether it still runs.
    #[must_use]
    pub fn alive(&self) -> Running {
        self.handle.alive()
    }

    /// Asks it to end, through its handle.
    ///
    /// # Errors
    /// The request could not be sent.
    pub fn stop(&self) -> Result<Ended, OsRefusal> {
        self.handle.stop()
    }
}

impl std::fmt::Debug for Started {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Started({}, {})", self.process.0, self.person)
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

/// Pattern: Strategy - starts and ends programs, and reads the process list.
pub trait Processes: Send + Sync {
    /// Starts `program` with `arguments`, DETACHED from the caller, as `person` and as nobody else (never as root; a family whose
    /// process is root says no). Only a program of ours (`ProgramOrigin::Ours`): a tool of the system is refused. The program is run
    /// from the file that was checked (the opened file, or the verified path), not from a path looked up again. The environment is
    /// cleared to [`START_ENV`] and a fixed `PATH`; the arguments are separate values (no shell) and are readable by every process
    /// of the system: NEVER a secret in them. No input; output and error go to `log` (opened by the kernel for appending, see
    /// [`log_file`](crate::log_file)) or nowhere when there is none; its own session; its end is collected so it never lingers.
    ///
    /// # Errors
    /// The program could not be started: nothing runs.
    fn start(
        &self,
        program: &TrustedProgram,
        arguments: &[OsString],
        person: &SessionPerson,
        log: Option<&crate::LogFile>,
    ) -> Result<Started, OsRefusal>;

    /// Whether a process of the package with these `files` runs. Floors for a family: files are compared RESOLVED (device and inode),
    /// never by name; an executable whose link ends in " (deleted)" matches its path without that suffix; a script package (the
    /// process runs an interpreter) is `Unknown` unless the command line is compared. One unreadable process makes the answer
    /// `Unknown`, EXCEPT another user's process when `files.scope()` is `ThisUser` and the install root is not readable or
    /// executable by others (mode and owner read once); `System` scope never skips.
    fn running(&self, files: &PackageFiles) -> Running;

    /// Whether the started program still runs (through its handle).
    fn alive(&self, started: &Started) -> Running {
        started.alive()
    }

    /// Asks the started program to end (through its handle; a program that is gone is not signalled).
    ///
    /// # Errors
    /// The request could not be sent.
    fn stop(&self, started: &Started) -> Result<Ended, OsRefusal> {
        started.stop()
    }
}
