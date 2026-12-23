//! A program that is below a system place.
//!
//! Pattern: Value Object (parse, don't validate) - only the kernel functions [`trust_program`](crate::trust_program) and [`trust_system_tool`](crate::trust_system_tool) make one; the
//! constructor is private to the crate, so code cannot build one from a bare path. The facts are read by the kernel from the real files (the
//! walk of every level), never through a method a family can override, and the identity of the checked file (device and inode) is kept,
//! so a starter compares the file it opened with the file that was checked.

use std::path::{Path, PathBuf};

/// Pattern: Value Object - a program that a `Places` proved: below a system place, no link on the way, not writable by
/// others. It has no public constructor.
///
/// ```compile_fail
/// let program = fs_kernel_os::TrustedProgram::new(std::path::PathBuf::from("/usr/bin/true"), fs_kernel_os::ProgramOrigin::Ours, None);
/// ```
///
/// ```compile_fail
/// let program = fs_kernel_os::TrustedProgram { path: std::path::PathBuf::from("/usr/bin/true"), origin: fs_kernel_os::ProgramOrigin::Ours, identity: None };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedProgram {
    path: PathBuf,
    origin: ProgramOrigin,
    identity: Option<FileIdentity>,
}

/// Pattern: Value Object - which file was checked: the device and the inode, as the walk read them. A starter compares the file it
/// opened with this, so a file swapped after the check is never the one that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileIdentity {
    /// The device.
    pub device: u64,
    /// The inode.
    pub inode: u64,
}

/// Pattern: Value Object - which proof made a [`TrustedProgram`]. Closed on purpose, so a system tool never counts as one of ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramOrigin {
    /// One of our own programs, below the starter, the modules or the programs anchor (`trust_program`). May be started as the
    /// person. It is never elevated by this proof: only a listed system tool is (`trust_system_tool`).
    Ours,
    /// A tool of the system itself (`apt-get`, `dnf`), below a tools anchor and owned by root (`trust_system_tool`). May be
    /// elevated, and is REFUSED by `Processes::start`: it is never a person's program.
    SystemTool,
}

impl TrustedProgram {
    /// Only the kernel functions of `prove` call this, after their walk.
    pub(crate) fn new(
        path: PathBuf,
        origin: ProgramOrigin,
        identity: Option<FileIdentity>,
    ) -> Self {
        Self {
            path,
            origin,
            identity,
        }
    }

    /// A program made up for the TESTS of a family (feature `kit`): it has no identity, so a real starter refuses it.
    #[cfg(feature = "kit")]
    #[must_use]
    pub fn made_up_for_kit(path: PathBuf, origin: ProgramOrigin) -> Self {
        Self::new(path, origin, None)
    }

    /// The device and the inode of the file that was checked; `None` for a program made up for the kit.
    #[must_use]
    pub fn identity(&self) -> Option<FileIdentity> {
        self.identity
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
