//! One operating-system family.
//!
//! Pattern: Template (a family programs only its difference; every part it does not answer is asked of its parents, in
//! declared order) + Composite (the parts are small objects) + Null Object (the root answers every part `Away`).

use std::sync::Arc;

use crate::Host;

use crate::link::Way;
use crate::offered::first_here;
use crate::{
    ActivitySource, Confinement, FamilyName, Fit, Offered, PackageSystem, Places, Privilege,
    Processes, ScreenSource,
};

/// Pattern: Template - one operating-system family. Default methods ask the parents in declared order; the root answers
/// every part `Away` (fail closed). A family overrides only what differs. The registry picks the MOST DERIVED fitting
/// family. The link (how a program is reached) is a part like the others: [`OsFamily::link`]. `CallerSource` is no part: it
/// is the reader of the system on a stream and lives in `link` (sealed there, never built by a family).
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

    /// The screens and windows the machine shows (a list only, no pixels); away where the family cannot list them.
    fn screen(&self) -> Offered<'_, dyn ScreenSource> {
        first_here("os.screen", self.parents(), |p| p.screen())
    }

    /// Confining the running process (what it may reach once it parses untrusted files); away where the family has no way.
    fn confinement(&self) -> Offered<'_, dyn Confinement> {
        first_here("os.confinement", self.parents(), |p| p.confinement())
    }

    /// The way a program of this family is reached (the Unix socket, the Windows pipe): away where the family has none. The
    /// identity of whoever is on it is read in `link` and nowhere else; a family hands over a stream, never a fact.
    fn link(&self) -> Offered<'_, dyn Way> {
        first_here("os.link", self.parents(), |p| p.link())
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
