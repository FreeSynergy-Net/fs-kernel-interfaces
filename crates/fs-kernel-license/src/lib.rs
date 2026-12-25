//! The license standard: what a license lets someone do, answered by the license itself.
//!
//! * [`License`] - one license of one thing. [`may`](License::may) answers a [`Ruling`](fs_kernel_decision::Ruling) of
//!   [`Granted`] (the basis and EVERY duty that comes with the yes) or [`Denied`]; what a license does not state is not
//!   allowed; a missing fact or an `OR` without a recorded choice is a not-yet, never a yes.
//! * [`LicenseName`] - an SPDX expression (the `spdx` crate inside); `OR` is the licensee's recorded choice, `AND` applies
//!   both, `WITH` reads an exception row.
//! * [`Policy`], [`Permission`], [`Rule`], [`Duty`], [`Constraint`] - the ODRL subset. Actions, duties and operands are
//!   words of the vocabulary ([`Term`]), data, not an enum; a constraint ([`Until`], [`Purpose`], ...) is an object.
//! * [`KnownPolicies`] - the port to the table of known licenses (data; [`PolicyTable`] holds rows, [`NoTable`] is the floor:
//!   nothing known, nothing allowed).
//! * Export: [`License::combine`], [`License::proposed_export`] and [`License::accepts_export`] - an export is never looser
//!   than any source. A personal [`Override`] stays with its person unless its claim says it may be passed on.
//! * [`Claim`] says where a statement came from ([`Provenance`]), who stated it ([`StatedBy`]), when, in which words.
//!
//! * [`KnownLicenses`] - the table of known licenses (LC-2): data that ships with the crate (`data/known-licenses.toml`), every
//!   row states every column, a file that does not read gives NO rows (nothing known, nothing allowed).
//!
//! Deliberately not here: reading license files of other projects, enforcement (the door enforces; this only
//! answers), and any license policy in code.
//!
//! Pattern: Specification on the decision standard - the license answers for itself. Deviation: a duty names an action
//! (as in ODRL), so [`DutyKind`] is the same word type as [`Action`].

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod accepted;
mod basis;
mod branch;
mod claim;
mod conflict;
mod constraint;
mod containment;
mod denial;
mod duty;
mod granted;
mod kinds;
#[cfg(feature = "conformance")]
pub mod kit;
mod known;
mod known_licenses;
mod license;
mod license_accepts;
mod license_join;
mod license_key;
mod license_may;
mod license_name;
mod license_problem;
mod looser;
mod operand;
mod permission;
mod personal_override;
mod policy;
mod purpose;
mod rule;
mod stated_by;
mod table_problem;
mod term;
mod unmet;
mod until;
mod use_context;

pub use accepted::Accepted;
pub use basis::Basis;
pub use claim::Claim;
pub use conflict::Conflict;
pub use constraint::{Constraint, incomparable, unknown_fact};
pub use denial::{Denial, Denied};
pub use duty::Duty;
pub use fs_kernel_types::{Origin, PersonProfileRef, Provenance};
pub use granted::Granted;
pub use known::{KnownPolicies, NoTable, PolicyTable};
pub use known_licenses::KnownLicenses;
pub use license::License;
pub use license_key::LicenseKey;
pub use license_name::LicenseName;
pub use license_problem::LicenseProblem;
pub use looser::{Excess, Loosening, Looser};
pub use operand::Operand;
pub use permission::Permission;
pub use personal_override::{Override, Reach};
pub use policy::Policy;
pub use purpose::Purpose;
pub use rule::Rule;
pub use stated_by::StatedBy;
pub use table_problem::{RowSource, TableProblem};
pub use term::{Action, DutyKind, TERM_MAX, Term};
pub use unmet::Unmet;
pub use until::Until;
pub use use_context::UseContext;
