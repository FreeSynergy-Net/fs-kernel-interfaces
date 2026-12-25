//! A fake family.
//!
//! Pattern: Template (test double) - a family built from parts: each part is asked of the parents, own, or declared away.

use std::sync::Arc;

use crate::Host;
use crate::OsRefusal;

use crate::offered::first_here;
use crate::{
    ActivitySource, FamilyName, Fit, Offered, OsFamily, PackageSystem, Places, Privilege,
    Processes, ScreenSource,
};

/// Pattern: Value Object - what a family says about ONE part.
pub enum Stand<T: ?Sized> {
    /// Ask the parents (the default of the template).
    Ask,
    /// This family brings the part.
    Own(Arc<T>),
    /// This family declares the part away, whatever its parents say.
    Away,
}

type FitRule = Box<dyn Fn(&Host) -> Fit + Send + Sync>;

/// Pattern: Template (test double) - a family with parents, a fit rule and a stand per part.
pub struct FakeFamily {
    name: FamilyName,
    parents: Vec<Arc<dyn OsFamily>>,
    fit: FitRule,
    /// The stand on `privilege`.
    pub privilege: Stand<dyn Privilege>,
    /// The stand on `places`.
    pub places: Stand<dyn Places>,
    /// The stand on `processes`.
    pub processes: Stand<dyn Processes>,
    /// The stand on `activity`.
    pub activity: Stand<dyn ActivitySource>,
    /// The stand on `screen`.
    pub screen: Stand<dyn ScreenSource>,
    /// The package systems of this family.
    pub packages: Vec<Arc<dyn PackageSystem>>,
}

impl FakeFamily {
    /// A family `name` under `parents` that fits where `fit` says; every part asks the parents.
    #[must_use]
    pub fn new(
        name: FamilyName,
        parents: Vec<Arc<dyn OsFamily>>,
        fit: impl Fn(&Host) -> Fit + Send + Sync + 'static,
    ) -> Self {
        Self {
            name,
            parents,
            fit: Box::new(fit),
            privilege: Stand::Ask,
            places: Stand::Ask,
            processes: Stand::Ask,
            activity: Stand::Ask,
            screen: Stand::Ask,
            packages: Vec::new(),
        }
    }

    /// The root: no parent, fits no host.
    #[must_use]
    pub fn root(name: FamilyName) -> Self {
        Self::new(name, Vec::new(), |_| Fit::No)
    }
}

fn stand<'a, T: ?Sized>(
    stand: &'a Stand<T>,
    part: &'static str,
    parents: &'a [Arc<dyn OsFamily>],
    ask: impl Fn(&'a dyn OsFamily) -> Offered<'a, T>,
) -> Offered<'a, T> {
    match stand {
        Stand::Ask => first_here(part, parents, ask),
        Stand::Own(own) => Offered::Here(own.as_ref()),
        Stand::Away => Offered::Away(OsRefusal::unsupported(part, "declared away by this family")),
    }
}

impl OsFamily for FakeFamily {
    fn name(&self) -> &FamilyName {
        &self.name
    }

    fn parents(&self) -> &[Arc<dyn OsFamily>] {
        &self.parents
    }

    fn fits(&self, host: &Host) -> Fit {
        (self.fit)(host)
    }

    fn privilege(&self) -> Offered<'_, dyn Privilege> {
        stand(&self.privilege, "os.privilege", &self.parents, |p| {
            p.privilege()
        })
    }

    fn places(&self) -> Offered<'_, dyn Places> {
        stand(&self.places, "os.places", &self.parents, |p| p.places())
    }

    fn processes(&self) -> Offered<'_, dyn Processes> {
        stand(&self.processes, "os.processes", &self.parents, |p| {
            p.processes()
        })
    }

    fn activity(&self) -> Offered<'_, dyn ActivitySource> {
        stand(&self.activity, "os.activity", &self.parents, |p| {
            p.activity()
        })
    }

    fn screen(&self) -> Offered<'_, dyn ScreenSource> {
        stand(&self.screen, "os.screen", &self.parents, |p| p.screen())
    }

    fn own_package_systems(&self) -> Vec<&dyn PackageSystem> {
        self.packages.iter().map(AsRef::as_ref).collect()
    }
}
