//! One operating-system family.
//!
//! Pattern: Template (a family programs only its difference; every part it does not answer is asked of its parents, in
//! declared order) + Composite (the parts are small objects) + Null Object (the root answers every part `Away`).

use std::sync::Arc;

use fs_kernel_interfaces::object::Host;

use crate::offered::first_here;
use crate::{
    ActivitySource, Confinement, FamilyName, Fit, Offered, PackageSystem, Places, Privilege,
    Processes,
};

/// Pattern: Template - one operating-system family. Default methods ask the parents in declared order; the root answers
/// every part `Away` (fail closed). A family overrides only what differs. The registry picks the MOST DERIVED fitting
/// family. `CallerSource` is deliberately NOT a part: it lives once in `fs-rpc` (contract D3).
pub trait OsFamily: Send + Sync {
    /// The name of this family.
    fn name(&self) -> &FamilyName;

    /// The declared parents (`extends`), in the order they are asked; drawable as the family graph. Empty only for the root.
    fn parents(&self) -> &[Arc<dyn OsFamily>];

    /// Whether this family is the machine.
    fn fits(&self, host: &Host) -> Fit;

    /// Elevation of one program, asked of the person every time.
    fn privilege(&self) -> Offered<'_, dyn Privilege> {
        first_here("os.privilege", self.parents(), |p| p.privilege())
    }

    /// Where programs and data live; the one place that makes a program trusted.
    fn places(&self) -> Offered<'_, dyn Places> {
        first_here("os.places", self.parents(), |p| p.places())
    }

    /// Starting trusted programs as the person of the session; asking whether a package is running.
    fn processes(&self) -> Offered<'_, dyn Processes> {
        first_here("os.processes", self.parents(), |p| p.processes())
    }

    /// Whether the person is active or idle.
    fn activity(&self) -> Offered<'_, dyn ActivitySource> {
        first_here("os.activity", self.parents(), |p| p.activity())
    }

    /// Confining the running process (what it may reach once it parses untrusted files); away where the family has no way.
    fn confinement(&self) -> Offered<'_, dyn Confinement> {
        first_here("os.confinement", self.parents(), |p| p.confinement())
    }

    /// The package systems of THIS family only (none by default).
    fn own_package_systems(&self) -> Vec<&dyn PackageSystem> {
        Vec::new()
    }

    /// The package systems of this family and its parents, own first, a name once; none = installing is declared away.
    fn package_systems(&self) -> Vec<&dyn PackageSystem> {
        let mut all = self.own_package_systems();
        for parent in self.parents() {
            for system in parent.package_systems() {
                if all.iter().all(|seen| seen.name() != system.name()) {
                    all.push(system);
                }
            }
        }
        all
    }

    /// The names of every family above this one (parents, their parents ...), each once, nearest first.
    fn ancestors(&self) -> Vec<FamilyName> {
        let mut names: Vec<FamilyName> = Vec::new();
        for parent in self.parents() {
            for name in std::iter::once(parent.name().clone()).chain(parent.ancestors()) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }
}
