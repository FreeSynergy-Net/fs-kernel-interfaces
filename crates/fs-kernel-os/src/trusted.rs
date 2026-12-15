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
}

impl TrustedProgram {
    /// Only `Places::trusted` calls this, after the check.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The absolute path of the program.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}
