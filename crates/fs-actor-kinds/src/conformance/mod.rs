//! The shared rules of the traits of this contract, run by every implementor. Skeleton: the rows that need no resolution.
//!
//! Pattern: Template Method (a fixed list of rows against the object under test). Test equipment, feature `conformance`.
//! It follows the ROWS, not semver: a new row is meant to break every fixture. An empty answer is green.

mod directory;
mod entries;
mod facts;
mod merge;

pub use directory::check_directory;
pub use entries::{check_ability, check_kind, check_rule};
pub use facts::check_facts;
pub use merge::check_try_step;

/// Pattern: Value Object - one broken row.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fault {
    /// The row.
    pub rule: &'static str,
    /// What broke it.
    pub about: String,
}

#[derive(Default)]
struct Rows(Vec<Fault>);

impl Rows {
    fn check(&mut self, holds: bool, rule: &'static str, about: &dyn std::fmt::Display) {
        if !holds {
            self.0.push(Fault {
                rule,
                about: about.to_string(),
            });
        }
    }
}
