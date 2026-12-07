//! A profile: named, stored data that says what holds for one stage, level or run.
//!
//! Pattern: Strategy in a Registry ([`ProfileSubject`]) + Port ([`Permits`]) - the kind `Profile` is stored ONCE (settings module);
//! what a profile is FOR is a subject object (`settings`, `tests`, `run`, `trust`). A new use is a new subject, a new stage is a new
//! profile as data. Deviation: no profile type here - a stored profile is read as a [`Node`] like every other object.
//! Whatever runs under a profile never picks or changes its own profile: the receiving end of the link stamps it from the connection.

use crate::module::Refusal;

use super::{Keyed, Node, Permit, Reply};

/// Pattern: Value Object - the name of a stored profile. Never empty.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProfileRef {
    name: String,
}

impl ProfileRef {
    /// The profile `name`.
    ///
    /// # Errors
    /// `bad-arguments`: `name` is empty.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn named(name: &str) -> Result<Self, Refusal> {
        if name.is_empty() {
            return Err(Refusal::of("bad-arguments", 400, "a profile has a name"));
        }
        Ok(Self { name: name.into() })
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Pattern: Strategy in a Registry - what a profile is for ([`Keyed::key`]: `settings`, `tests`, `run`, `trust`).
/// The store asks the subject BEFORE it keeps a profile; a profile no subject accepts is not stored.
pub trait ProfileSubject: Keyed + Send + Sync {
    /// Whether `profile` (the tree of the stored object) is a valid profile of this subject.
    ///
    /// # Errors
    /// `bad-arguments`: a field is missing or does not fit; `forbidden`: it would widen a hard limit (a profile only narrows).
    #[allow(clippy::result_large_err)]
    fn check(&self, profile: &Node) -> Result<(), Refusal>;
}

/// Pattern: Port (read side of a Repository) - where the receiving end of the link reads the permit of a run's profile.
/// The subject `run` stands behind it. A profile that is unknown or cannot be read is a refusal, never [`Permit::empty`] by
/// silence and never "no profile": the caller refuses the command.
pub trait Permits {
    /// The permit of `profile`.
    fn permit<'a>(&'a self, profile: &'a ProfileRef) -> Reply<'a, Permit>;
}
