//! The conformance kit of the OS contract: rows K1 to K20, and ONE fake per part.
//!
//! Every family repo runs these rows (section 7a.5); a row returns the broken rows as words, empty means conformant (the shape
//! of `check_package_state` in `fs-kernel-interfaces`).
//!
//! | row | function | holds when |
//! |---|---|---|
//! | K1 | [`check_root`] | the root answers every part away with a reason, has no package system, and fits no host |
//! | K2 | [`check_security_table`] | which family answers `privilege`, `processes` and `places` equals the golden table; any change is red until the table changes in a reviewed commit |
//! | K3 | [`check_one_family_per_host`] | over the host samples at most ONE most derived family fits; a tie is none; a profile naming an unknown family adds nothing, so the host gets what it fits without it (generic `linux`), or none |
//! | K4 | [`check_privilege`] | two asks are two prompts; a refused prompt is a `OsRefusal` and nothing ran |
//! | K5 | [`check_trusted`] | `Places::trusted` refuses a path outside the system places, a link on the way, a file writable by others (and `TrustedProgram` has no public constructor: compile-fail doc test) |
//! | K6 | [`check_places`] | every system anchor lies under the family's floors; the anchors of two persons never overlap; an environment variable is ignored |
//! | K7 | [`check_processes`] | `start` runs as the session person; `running` is `Unknown` when the list cannot be read, and that counts as yes |
//! | K8 | [`check_package_system`] | the state of a package system is absent, present with its version, or an error; "cannot ask" is never absent |
//! | K9 | [`check_activity`] | unavailable is an answer, never a guess |
//! | K10 | [`check_confinement`] | a plan that breaks a floor, asks no memory or more than the system gives is refused and changes nothing; a system that cannot confine says so and never claims a rule in force; a path a floor left out is said |
//! | K11 | [`check_package_work`] | a held package-manager lock reads as busy, a free one as idle, one that cannot be read (or a system that says nothing) as unknown; only idle settles |
//! | K12 | [`check_elevation_stages`] | a granted elevation reports `Asking` (before the run starts), `Running`, `Ended(Succeeded)` once each in order; a refused dialog `Asking`, `Ended(Cancelled)` and no run; no dialog possible exactly `Ended(NotAsked)`, a policy refusal exactly `Ended(Blocked)`, no run; a failed run `Ended(Failed)` |
//! | K14 | [`check_prepared_drop`] | a prepared file waits until it is dropped and leaves nothing behind afterwards |
//! | K15 | [`check_switching_defaults`] | what a package system does not override fails closed: no kept version, a downgrade is unsupported, nothing to tidy |
//! | K16 | [`check_package_origin`] | where a package came from is the system's own record: a name with no record is unknown (never a signer), a system that cannot be asked gives no origin, the batch question answers as the singles do |
//! | K17 | [`check_system_tool`] | `Places::system_tool` proves only a root-owned tool below a tools place, no link, not writable by others, absolute; a tool is no program of ours and the other way round |
//! | K18 | [`check_system_tool_never_started`] | `Processes::start` refuses a system tool: it is never a person's program |
//! | K19 | [`check_process_handle`] | a started program is held by its handle: alive, one stop request reaches it, then it is gone; a second stop signals nothing (no signal to a reused number) and is no error |
//! | K20 | [`check_screen`] | a source lists what it was given; a source that cannot be asked refuses and never answers with an empty list; a minimized window is listed as minimized |
//!
//! ROW NUMBERS IN USE: K1 to K20 (K13 is also the label of the last sub-checks of the elevation row K12). The NEXT FREE number is K21: keep this
//! table sorted and take the next one, so no number is used twice.
//!
//! K8 runs at the level of a package system; the state kit of the door (`check_package_state`) runs in `fs-os` over the generic
//! door for every system of a family. Pattern: Template Method (a fixed list of rows) with one Strategy function per row.
//! Test equipment: feature `kit`.

mod facts;
mod fake_activity;
mod fake_confinement;
mod fake_family;
mod fake_package;
mod fake_places;
mod fake_privilege;
mod fake_processes;
mod fake_screen;
mod hosts;
mod rows_confinement;
mod rows_family;
mod rows_places;
mod rows_process;
mod rows_run;
mod rows_screen;

pub use fake_activity::FakeActivity;
pub use fake_confinement::FakeConfinement;
pub use fake_family::{FakeFamily, Stand};
pub use fake_package::FakePackageSystem;
pub use fake_places::FakePlaces;
pub use fake_privilege::FakePrivilege;
pub use fake_processes::{FakeProcesses, ProcessesCase};
pub use fake_screen::FakeScreen;
pub use hosts::{HostSample, samples};
pub use rows_confinement::{ConfinementFixture, check_confinement};
pub use rows_family::{SecurityRow, check_one_family_per_host, check_root, check_security_table};
pub use rows_places::{PlacesFixture, check_places, check_system_tool, check_trusted};
pub use rows_process::{
    ProcessesFixture, check_activity, check_package_origin, check_package_system,
    check_package_work, check_prepared_drop, check_process_handle, check_processes,
    check_switching_defaults, check_system_tool_never_started,
};
pub use rows_run::{PrivilegeFixture, check_elevation_stages, check_privilege};
pub use rows_screen::check_screen;
