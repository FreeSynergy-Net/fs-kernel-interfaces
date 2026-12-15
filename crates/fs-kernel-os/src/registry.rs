//! Picking the family of a host.
//!
//! Pattern: Registry (`fs-kernel-registry`) + Strategy selection - the CODE families are registered by name; the picker
//! chooses the most derived family that fits the host. Anything unclear is NO family (fail closed): never "the first one".

use std::sync::Arc;

use fs_kernel_interfaces::object::Host;
use fs_kernel_registry::{Keyed, Refused, Registry};
use fs_types::contract_name::CheckedName;

use crate::{DistroProfiles, FamilyName, OsFamily};

/// Pattern: Result Object - why no family was picked.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoFamily {
    /// No registered family fits the host (macOS, a BSD, an unknown system, a profile naming an unknown family).
    NoneFits,
    /// Several unrelated families fit equally: not one of them is picked.
    Tie(Vec<FamilyName>),
}

impl std::fmt::Display for NoFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoneFits => f.write_str("no-family-fits"),
            Self::Tie(names) => {
                let names: Vec<&str> = names.iter().map(FamilyName::as_str).collect();
                write!(f, "no-family-tie: {}", names.join(" "))
            }
        }
    }
}

impl std::error::Error for NoFamily {}

/// Pattern: Adapter - a family in the registry (keyed by its name).
struct Registered(Arc<dyn OsFamily>);

impl Keyed for Registered {
    fn key(&self) -> &str {
        self.0.name().as_str()
    }
}

/// Pattern: Registry - the code families, and the profiles that name them.
pub struct FamilyRegistry {
    families: Registry<Registered>,
    profiles: DistroProfiles,
}

impl FamilyRegistry {
    /// An empty registry with `profiles`.
    #[must_use]
    pub fn new(profiles: DistroProfiles) -> Self {
        Self {
            families: Registry::new(),
            profiles,
        }
    }

    /// Registers `family`.
    ///
    /// # Errors
    /// The name is taken: a second family under a name is never a replacement.
    pub fn register(&mut self, family: Arc<dyn OsFamily>) -> Result<(), Refused> {
        self.families.register(Box::new(Registered(family)))?;
        Ok(())
    }

    /// Every registered family, in name order.
    pub fn families(&self) -> impl Iterator<Item = &Arc<dyn OsFamily>> {
        self.families.iter().map(|entry| &entry.0)
    }

    /// The family named `name`.
    #[must_use]
    pub fn get(&self, name: &FamilyName) -> Option<&Arc<dyn OsFamily>> {
        self.families.get(name.as_str()).map(|entry| &entry.0)
    }

    /// The most derived family that fits `host`: every candidate (a family whose `fits` says yes, or one a matching profile
    /// names) is dropped when another candidate extends it; exactly one left is the pick.
    ///
    /// # Errors
    /// [`NoFamily::NoneFits`], or [`NoFamily::Tie`] when unrelated families remain.
    pub fn pick(&self, host: &Host) -> Result<Arc<dyn OsFamily>, NoFamily> {
        let mut candidates: Vec<&Arc<dyn OsFamily>> = self
            .families
            .iter()
            .map(|entry| &entry.0)
            .filter(|family| family.fits(host).is_yes())
            .collect();
        for named in self.profiles.named_for(host) {
            if let Some(family) = self.get(named) {
                if candidates.iter().all(|seen| seen.name() != family.name()) {
                    candidates.push(family);
                }
            }
        }
        let names: Vec<FamilyName> = candidates.iter().map(|f| f.name().clone()).collect();
        let mut leaves: Vec<&Arc<dyn OsFamily>> = candidates
            .into_iter()
            .filter(|one| {
                !names
                    .iter()
                    .any(|other| other != one.name() && self.extends(other, one.name()))
            })
            .collect();
        match leaves.len() {
            0 => Err(NoFamily::NoneFits),
            1 => Ok(Arc::clone(leaves.remove(0))),
            _ => Err(NoFamily::Tie(
                leaves.iter().map(|f| f.name().clone()).collect(),
            )),
        }
    }

    /// Whether the family `child` has `ancestor` above it.
    fn extends(&self, child: &FamilyName, ancestor: &FamilyName) -> bool {
        self.get(child)
            .is_some_and(|family| family.ancestors().contains(ancestor))
    }
}
