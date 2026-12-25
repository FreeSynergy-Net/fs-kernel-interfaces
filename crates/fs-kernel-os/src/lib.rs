//! The contract `os` of FreeSynergy: the ONE operating-system object.
//!
//! * [`OsFamily`] - one family (`os`, `unix`, `linux`, `linux-fedora`, `windows` ...) as a template: it programs only its
//!   difference, every part it does not answer is asked of its declared parents, and the root answers every part
//!   [`Offered::Away`] (fail closed).
//! * The parts, each [`Offered`] as here or away: [`Privilege`] (asks the person every time), [`Places`] (the anchors and the
//!   ONE check that makes a [`TrustedProgram`]), [`Processes`] (start as the person, `running` with `Unknown` counting as
//!   yes), [`ActivitySource`] (active, idle or unavailable, never a guess), [`ScreenSource`] (the screens and windows that exist: a list
//!   only, no pixels), and 0..n [`PackageSystem`]s.
//!   [`OsFamily::link`] is a part too, asked like the others: the way a program is reached; the module [`link`] holds its traits and
//!   who is on the other end (the Caller is sealed there).
//! * [`FamilyRegistry`] picks the MOST DERIVED family that fits a host; a tie is no family. [`DistroProfiles`] are data that
//!   name a code family by words of `os-release`.
//! * The kit (feature `kit`): rows K1 to K9 and one fake per part.
//!
//! Deliberately not here: any family code (`fs-os-linux`, `fs-os-windows` and the other family crates), the generic `OsBackend`
//! door over a family (the door of `fs-kernel-interfaces` is unchanged), and `Native` of
//! `fs-lib-package-command`.
//!
//! A LEAF: no `fs-kernel-interfaces`, no `fs-kernel-catalogs`; the types it needs (`Host`, `Presence`, `PackageName`,
//! its own typed refusal `OsRefusal`) are its own, and the module edge maps them (decision Q92, step K1).
//!
//! Pattern: Template (a family programs only its difference) + Composite (the parts are small objects) + Null Object (the
//! root answers every part away). Deviation from the first cut: the reader `CallerSource` is no part (it lives in `link`).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// `OsRefusal` is the one refusal type of the contract (as in `fs-kernel-interfaces`).
#![allow(clippy::result_large_err)]

mod activity;
mod anchor;
mod confinement;
mod confinement_plan;
mod confinement_report;
mod confinement_resolve;
mod confinement_rights;
mod elevated_argument;
mod family;
mod fit;
mod held_peer;
mod host;
#[cfg(feature = "kit")]
pub mod kit;
pub mod link;
mod log_file;
mod names;
mod offered;
mod os_refusal;
mod own_home;
mod package_files;
mod package_ids;
mod package_launch;
mod package_native;
mod package_order;
mod package_origin;
mod package_system;
mod package_work;
mod place_refusal;
mod places;
mod plain_name;
mod presence;
mod private_file;
mod privilege;
mod processes;
mod profiles;
mod prove;
mod registry;
mod run_output;
mod screen;
mod session_person;
mod trusted;
pub mod windows_name;

pub use activity::{Activity, ActivitySource};
pub use anchor::{Anchor, PersonAnchors, SystemAnchors};
pub use confinement::Confinement;
pub use confinement_plan::{ConfinementPlan, ConfinementRefused};
pub use confinement_report::ConfinementReport;
pub use confinement_rights::DeviceRights;
pub use elevated_argument::{Argument, PrivatePath};
pub use family::OsFamily;
pub use fit::Fit;
pub use held_peer::HeldPeer;
pub use host::{Host, HostFact};
pub use log_file::{LogFile, log_file};
pub use names::{DistroWord, FamilyName, PackageSystemName, ProfileName};
pub use offered::Offered;
pub use os_refusal::{OsRefusal, OsRefusalKind};
pub use own_home::{OwnHome, own_home};
pub use package_files::{InstallScope, MAX_FILES, PackageFiles};
pub use package_ids::{PackageName, PackageNameRefusal, Pre, Stage, Version};
pub use package_launch::Launch;
pub use package_native::Native;
pub use package_order::Order;
pub use package_origin::{Fingerprint, KeyId, Origin, RepoId, SignatureClaim};
pub use package_system::{Fact, PackageSystem, Prepared, Together};
pub use package_work::PackageWork;
pub use place_refusal::PlaceRefusal;
pub use places::Places;
pub use plain_name::NAME_MAX;
pub use presence::{PACKAGE_STATE, Presence, SystemVersion};
pub use private_file::{MAX_PRIVATE_FILE, PrivateFile, PrivateFileRefusal, Written, private_file};
pub use privilege::{ElevatedRun, ElevationEnd, ElevationStage, Ended, Privilege, RootRun};
pub use processes::{ProcessHandle, ProcessId, Processes, Running, START_ENV, Started};
pub use profiles::{DistroProfile, DistroProfiles, FACT_ID, FACT_ID_LIKE, ProfileTableError};
pub use prove::{declare_binary, trust_declared, trust_program, trust_system_tool};
pub use registry::{FamilyRegistry, NoFamily};
pub use run_output::{BUFFER_BYTES, Finished, MAX_BYTES, MAX_LINES, RunOutput, TailBuffer};
pub use screen::{ScreenId, ScreenInfo, ScreenSource, WindowId, WindowInfo};
pub use session_person::{SESSION_PERSON_MAX, SessionPerson};
pub use trusted::{DeclaredBinary, FileIdentity, ProgramOrigin, TrustedProgram};
