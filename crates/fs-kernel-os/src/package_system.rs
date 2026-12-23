//! One way a system keeps packages.
//!
//! Pattern: Strategy - `rpm`, `deb`, `msi`, `own-files`. Lifted from `SystemFormat`, `Together` and `Prepared` of
//! `fs-lib-package-command` (dissolved in the kernel wave, decision 24.12.2026): the facts a system gives are here (state,
//! origin, launchable, the batch question), the rules around them (`Native`, commit) come to this crate next, the command
//! door and transactions go to `fs-module-packages`. Deviation: the three-valued state is `Presence` of the door (same values).

use std::ffi::OsStr;

use crate::OsRefusal;
use crate::Presence;
use crate::{Launch, Origin, PackageName, RootRun, Version};

use crate::{PackageSystemName, PackageWork};

/// What the batch question answers for one name: its state and its origin, or why the system could not be asked.
pub type Fact = Result<(Presence, Origin), OsRefusal>;

/// Pattern: Strategy - one system's packages.
pub trait PackageSystem: Send + Sync {
    /// The name of this system.
    fn name(&self) -> &PackageSystemName;

    /// What the system has under exactly this name.
    ///
    /// # Errors
    /// The system cannot be asked: never answered as `Absent`.
    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal>;

    /// Makes `bytes` ready to be installed. Nothing of the system changes.
    ///
    /// # Errors
    /// That could not be done.
    fn prepare<'a>(
        &'a self,
        name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal>;

    /// Takes the installed package `name` away. The one elevated command of this step runs through `root`.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn remove(&self, name: &PackageName, root: RootRun<'_>) -> Result<(), OsRefusal>;

    /// Whether a package manager of this system is at work now (its lock held, its transaction open). A host that replaces or restarts what a
    /// package manager is replacing waits for [`PackageWork::settled`]. Fail closed: the default is [`PackageWork::Unknown`], which counts as at work, so a
    /// system that has not said how it is read never reads as free. Never blocks: it looks, it does not wait.
    fn at_work(&self) -> PackageWork {
        PackageWork::Unknown
    }

    /// Where the installed package `name` came from, as the package database the system itself checked records it (key id or
    /// fingerprint, repository hint). Never read from a file inside the package, argv or env. Fail closed: the default says
    /// [`Origin::Unknown`], which matches nothing, so a system that says nothing is never read as "ours".
    ///
    /// # Errors
    /// The system cannot be asked: that is no answer of [`Origin::Unknown`] either.
    fn origin(&self, _name: &PackageName) -> Result<Origin, OsRefusal> {
        Ok(Origin::Unknown)
    }

    /// The program of the installed package `name` a person may start, named from the package's own file list. Starts
    /// nothing. The default finds none.
    ///
    /// # Errors
    /// The system cannot be asked.
    fn launchable(&self, _name: &PackageName) -> Result<Option<Launch>, OsRefusal> {
        Ok(None)
    }

    /// The state and the origin of every name in ONE question (the batch question of `package.list`). The default asks the
    /// singles in order; a kind that can answer with one call of its package manager overrides it. One entry per name, in order.
    fn facts(&self, names: &[PackageName]) -> Vec<(PackageName, Fact)> {
        names
            .iter()
            .map(|name| {
                let both = self.state(name).and_then(|s| Ok((s, self.origin(name)?)));
                (name.clone(), both)
            })
            .collect()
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
    fn install(&self, files: &[&OsStr], root: RootRun<'_>) -> Result<(), OsRefusal>;
}

/// Pattern: RAII guard - a file that waits; dropping the value removes it.
pub trait Prepared {
    /// Name and version INSIDE the file; `None`: the version cannot be named.
    ///
    /// # Errors
    /// The file cannot be read.
    fn holds(&self) -> Result<(PackageName, Option<Version>), OsRefusal>;

    /// Installs the file.
    ///
    /// # Errors
    /// The package manager did not do it.
    fn install(&self, root: RootRun<'_>) -> Result<(), OsRefusal>;

    /// What the package manager is given for this file in a run of [`Together`].
    fn operand(&self) -> Option<&OsStr> {
        None
    }
}
