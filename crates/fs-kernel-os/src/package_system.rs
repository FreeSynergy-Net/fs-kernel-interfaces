//! One way a system keeps packages.
//!
//! Pattern: Strategy - `rpm`, `deb`, `msi`, `own-files`. Lifted from `SystemFormat`, `Together` and `Prepared` of
//! `fs-lib-package-command` in meaning, plus the name. `Native` (door rules, proof, way back, transaction) stays written
//! ONCE there and takes any `PackageSystem`. Deviation: the three-valued state is `Presence` of the door (same values).

use std::ffi::OsStr;

use fs_kernel_catalogs::software::{PackageName, Version};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Presence;

use crate::{PackageSystemName, PackageWork};

/// Pattern: Strategy - one system's packages.
pub trait PackageSystem: Send + Sync {
    /// The name of this system.
    fn name(&self) -> &PackageSystemName;

    /// What the system has under exactly this name.
    ///
    /// # Errors
    /// The system cannot be asked: never answered as `Absent`.
    fn state(&self, name: &PackageName) -> Result<Presence, Refusal>;

    /// Makes `bytes` ready to be installed. Nothing of the system changes.
    ///
    /// # Errors
    /// That could not be done.
    fn prepare<'a>(
        &'a self,
        name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, Refusal>;

    /// Takes the installed package `name` away.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn remove(&self, name: &PackageName) -> Result<(), Refusal>;

    /// Whether a package manager of this system is at work now (its lock held, its transaction open). A host that replaces or restarts what a
    /// package manager is replacing waits for [`PackageWork::settled`]. Fail closed: the default is [`PackageWork::Unknown`], which counts as at work, so a
    /// system that has not said how it is read never reads as free. Never blocks: it looks, it does not wait.
    fn at_work(&self) -> PackageWork {
        PackageWork::Unknown
    }

    /// How this system installs several files in ONE run; `None`: it cannot.
    fn together(&self) -> Option<&dyn Together> {
        None
    }
}

/// Pattern: Strategy - one run of the package manager for several files.
pub trait Together {
    /// Installs the files, named as [`Prepared::operand`] names them.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn install(&self, files: &[&OsStr]) -> Result<(), Refusal>;
}

/// Pattern: RAII guard - a file that waits; dropping the value removes it.
pub trait Prepared {
    /// Name and version INSIDE the file; `None`: the version cannot be named.
    ///
    /// # Errors
    /// The file cannot be read.
    fn holds(&self) -> Result<(PackageName, Option<Version>), Refusal>;

    /// Installs the file.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn install(&self) -> Result<(), Refusal>;

    /// What the package manager is given for this file in a run of [`Together`].
    fn operand(&self) -> Option<&OsStr> {
        None
    }
}
