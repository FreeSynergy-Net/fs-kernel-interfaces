//! The fake package system.
//!
//! Pattern: Test double - a package system with a few installed names, and one that cannot be asked.

use std::collections::BTreeMap;

use fs_kernel_catalogs::software::PackageName;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Presence;

use crate::{PackageSystem, PackageSystemName, Prepared};

/// Pattern: Test double - a [`PackageSystem`] over a map of installed names.
pub struct FakePackageSystem {
    name: PackageSystemName,
    installed: BTreeMap<String, String>,
    askable: bool,
    guesses_absent: bool,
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
        }
    }

    /// The same system, but its program fails: it cannot be asked.
    #[must_use]
    pub fn unaskable(mut self) -> Self {
        self.askable = false;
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

    fn state(&self, name: &PackageName) -> Result<Presence, Refusal> {
        if !self.askable {
            return if self.guesses_absent {
                Ok(Presence::Absent)
            } else {
                Err(Refusal::forbidden("the package system cannot be asked"))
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
    ) -> Result<Box<dyn Prepared + 'a>, Refusal> {
        Err(Refusal::forbidden("the fake prepares nothing"))
    }

    fn remove(&self, _name: &PackageName) -> Result<(), Refusal> {
        Err(Refusal::forbidden("the fake removes nothing"))
    }
}
