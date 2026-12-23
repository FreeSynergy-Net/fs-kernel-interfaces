//! The contract `os` of FreeSynergy: the ONE operating-system object.
//!
//! * [`OsFamily`] - one family (`os`, `unix`, `linux`, `linux-fedora`, `windows` ...) as a template: it programs only its
//!   difference, every part it does not answer is asked of its declared parents, and the root answers every part
//!   [`Offered::Away`] (fail closed).
//! * The parts, each [`Offered`] as here or away: [`Privilege`] (asks the person every time), [`Places`] (the anchors and the
//!   ONE check that makes a [`TrustedProgram`]), [`Processes`] (start as the person, `running` with `Unknown` counting as
//!   yes), [`ActivitySource`] (active, idle or unavailable, never a guess), and 0..n [`PackageSystem`]s.
//!   `CallerSource` is deliberately not a part: it lives once in `fs-rpc` (contract D3).
//! * [`FamilyRegistry`] picks the MOST DERIVED family that fits a host; a tie is no family. [`DistroProfiles`] are data that
//!   name a code family by words of `os-release`.
//! * The kit (feature `kit`): rows K1 to K9 and one fake per part.
//!
//! Deliberately not here: any family code (`fs-os`, `fs-os-unix`, `fs-os-linux`, `fs-os-windows`), the generic `OsBackend`
//! door over a family (in `fs-os`, the door of `fs-kernel-interfaces` is unchanged), and `Native` of
//! `fs-lib-package-command`.
//!
//! Pattern: Template (a family programs only its difference) + Composite (the parts are small objects) + Null Object (the
//! root answers every part away). Deviation from the first cut: `CallerSource` is no part.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// `Refusal` is the one refusal type of the contract (as in `fs-kernel-interfaces`).
#![allow(clippy::result_large_err)]

mod activity;
mod anchor;
mod confinement;
mod confinement_plan;
mod confinement_report;
mod confinement_resolve;
mod confinement_rights;
mod family;
mod fit;
#[cfg(feature = "kit")]
pub mod kit;
mod names;
mod offered;
mod package_system;
mod package_work;
mod place_refusal;
mod places;
mod plain_name;
mod privilege;
mod processes;
mod profiles;
mod registry;
mod session_person;
mod trusted;

pub use activity::{Activity, ActivitySource};
pub use anchor::{Anchor, PersonAnchors, SystemAnchors};
pub use confinement::Confinement;
pub use confinement_plan::{ConfinementPlan, ConfinementRefused};
pub use confinement_report::ConfinementReport;
pub use confinement_rights::DeviceRights;
pub use family::OsFamily;
pub use fit::Fit;
pub use names::{DistroWord, FamilyName, PackageSystemName, ProfileName};
pub use offered::Offered;
pub use package_system::{PackageSystem, Prepared, Together};
pub use package_work::PackageWork;
pub use place_refusal::PlaceRefusal;
pub use places::{Inspected, Links, Places, Writers};
pub use plain_name::NAME_MAX;
pub use privilege::{ElevatedRun, ElevationEnd, ElevationStage, Ended, Privilege};
pub use processes::{PackageFiles, ProcessId, Processes, Running, Started};
pub use profiles::{DistroProfile, DistroProfiles, FACT_ID, FACT_ID_LIKE, ProfileTableError};
pub use registry::{FamilyRegistry, NoFamily};
pub use session_person::{SESSION_PERSON_MAX, SessionPerson};
pub use trusted::TrustedProgram;
