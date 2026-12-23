//! The fake package system.
//!
//! Pattern: Test double - a package system with a few installed names, and one that cannot be asked.

use std::collections::BTreeMap;

use crate::OsRefusal;
use crate::PackageName;
use crate::Presence;

use crate::{PackageSystem, PackageSystemName, PackageWork, Prepared};

/// Pattern: Test double - a [`PackageSystem`] over a map of installed names.
pub struct FakePackageSystem {
    name: PackageSystemName,
    installed: BTreeMap<String, String>,
    askable: bool,
    guesses_absent: bool,
    work: Option<PackageWork>,
    guesses_idle: bool,
}

impl FakePackageSystem {
    /// A system `name` that can be asked and has `installed` (name, version).
    #[must_use]
    pub fn new(name: PackageSystemName, installed: &[(&str, &str)]) -> Self {
        Self {
            name,
            installed: installed
                .iter()
                .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
                .collect(),
            askable: true,
            guesses_absent: false,
            work: None,
            guesses_idle: false,
        }
    }

    /// The same system, but its program fails: it cannot be asked.
    #[must_use]
    pub fn unaskable(mut self) -> Self {
        self.askable = false;
        self
    }

    /// The same system, whose lock reads as `work` (without this call it says nothing: the trait default, `Unknown`).
    #[must_use]
    pub fn with_work(mut self, work: PackageWork) -> Self {
        self.work = Some(work);
        self
    }

    /// The MUTANT the row K11 must catch: a lock that cannot be read is answered `Idle`.
    #[must_use]
    pub fn guessing_idle(mut self) -> Self {
        self.guesses_idle = true;
        self
    }

    /// The MUTANT the row K8 must catch: "cannot ask" is answered `Absent`.
    #[must_use]
    pub fn guessing_absent(mut self) -> Self {
        self.guesses_absent = true;
        self
    }
}

impl PackageSystem for FakePackageSystem {
    fn name(&self) -> &PackageSystemName {
        &self.name
    }

    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        if !self.askable {
            return if self.guesses_absent {
                Ok(Presence::Absent)
            } else {
                Err(OsRefusal::forbidden("the package system cannot be asked"))
            };
        }
        Ok(self
            .installed
            .get(name.as_str())
            .map_or(Presence::Absent, |version| Presence::present(version)))
    }

    fn prepare<'a>(
        &'a self,
        _name: &PackageName,
        _bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        Err(OsRefusal::forbidden("the fake prepares nothing"))
    }

    fn at_work(&self) -> PackageWork {
        match self.work {
            Some(PackageWork::Unknown) | None if self.guesses_idle => PackageWork::Idle,
            Some(work) => work,
            None => PackageWork::Unknown,
        }
    }

    fn remove(&self, _name: &PackageName) -> Result<(), OsRefusal> {
        Err(OsRefusal::forbidden("the fake removes nothing"))
    }
}
