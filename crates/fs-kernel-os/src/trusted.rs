//! A program that is below a system place.
//!
//! Pattern: Value Object (parse, don't validate) - only [`Places::trusted`](crate::Places::trusted) makes one; the
//! constructor is private to the crate, so code cannot build one from a bare path. It is only as honest as the `Places`
//! that proved it (its `inspect` reads the facts): a `TrustedProgram` is no proof against a lying `Places`, so every
//! `Privilege` and `Processes` kind must re-prove the program with its OWN family's `Places` (open card, security).

use std::path::{Path, PathBuf};

/// Pattern: Value Object - a program that a `Places` proved: below a system place, no link on the way, not writable by
/// others. It has no public constructor.
///
/// ```compile_fail
/// let program = fs_kernel_os::TrustedProgram::new(std::path::PathBuf::from("/usr/bin/true"));
/// ```
///
/// ```compile_fail
/// let program = fs_kernel_os::TrustedProgram { path: std::path::PathBuf::from("/usr/bin/true") };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedProgram {
    path: PathBuf,
    origin: ProgramOrigin,
}

/// Pattern: Value Object - which proof made a [`TrustedProgram`]. Closed on purpose, so a system tool never counts as one of ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramOrigin {
    /// One of our own programs, below the starter, the modules or the programs anchor (`Places::trusted`). May be started as the
    /// person and may be elevated.
    Ours,
    /// A tool of the system itself (`apt-get`, `dnf`), below a tools anchor and owned by root (`Places::system_tool`). May be
    /// elevated, and is REFUSED by `Processes::start`: it is never a person's program.
    SystemTool,
}

impl TrustedProgram {
    /// Only `Places::trusted` and `Places::system_tool` call this, after their check.
    pub(crate) fn new(path: PathBuf, origin: ProgramOrigin) -> Self {
        Self { path, origin }
    }

    /// Which proof made this program.
    #[must_use]
    pub fn origin(&self) -> ProgramOrigin {
        self.origin
    }

    /// The absolute path of the program.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}
