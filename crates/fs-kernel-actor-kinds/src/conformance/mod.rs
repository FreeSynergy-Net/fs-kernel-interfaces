//! The shared rules of the traits of this contract, run by every implementor. Skeleton: the rows that need no resolution.
//!
//! Pattern: Template Method (a fixed list of rows against the object under test). Test equipment, feature `conformance`.
//! It follows the ROWS, not semver: a new row is meant to break every fixture. An empty answer is green.

mod change;
mod consent;
mod consent_lifetime;
mod directory;
mod entries;
mod facts;
mod home;
mod merge;
mod rows;

pub use change::check_change;
pub use consent::check_consent;
pub use directory::check_directory;
pub use entries::{check_ability, check_kind, check_rule};
pub use facts::check_facts;
pub use home::check_home_keys;
pub use merge::check_try_step;
pub use rows::Fault;
use rows::Rows;
