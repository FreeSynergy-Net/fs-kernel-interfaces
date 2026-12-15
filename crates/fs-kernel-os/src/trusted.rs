//! A program that is below a system place.
//!
//! Pattern: Value Object (parse, don't validate) - only [`Places::trusted`](crate::Places::trusted) makes one; the
//! constructor is private to the crate, so no module or host code can start or elevate a program that was not proved.

use std::path::{Path, PathBuf};

/// Pattern: Value Object - a program that `Places` proved: below a system place, no link on the way, not writable by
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
