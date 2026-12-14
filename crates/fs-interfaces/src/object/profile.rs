//! A profile: named, stored data that says what holds for one stage, level or run.
//!
//! Pattern: Strategy in a Registry ([`ProfileSubject`]) + Port ([`Permits`]) - the kind `Profile` is stored ONCE (settings module);
//! what a profile is FOR is a subject object (`settings`, `tests`, `run`, `trust`). A new use is a new subject, a new stage is a new
//! profile as data. Deviation: no profile type here - a stored profile is read as a [`Node`] like every other object.
//! Whatever runs under a profile never picks or changes its own profile: the receiving end of the link stamps it from the connection.
//! A subject may bring profiles of its own ([`ProfileSubject::shipped`]); they are read-only and are never shadowed.

use crate::module::kinds;
use crate::module::{Context, Refusal};

use super::{Keyed, Node, Permit, Reply};

/// The prefix of the permit profile of a module seat (`seat.<provider>`). Reserved: nobody starts a run under it, the module that
/// is called ships these profiles as data.
pub const SEAT_PROFILE_PREFIX: &str = "seat.";

/// The longest name of a profile, in bytes.
pub const PROFILE_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a stored profile. It is the KEY (it stands in refusals and records), not what a person
/// calls it: 1 to [`PROFILE_NAME_MAX`] bytes of lower-case ASCII letters, digits, `-`, `_`, `.`, the first a letter or digit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProfileRef {
    name: String,
}

impl ProfileRef {
    /// The profile `name`.
    ///
    /// # Errors
    /// `bad-arguments`: `name` is not of the form above. The refusal does not repeat the name.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn named(name: &str) -> Result<Self, Refusal> {
        if !is_key(name) {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a profile name is 1 to 64 of a-z, 0-9, `-`, `_`, `.`, starting with a letter or digit",
            ));
        }
        Ok(Self { name: name.into() })
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Whether `name` is a profile key.
fn is_key(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    name.len() <= PROFILE_NAME_MAX
        && name.bytes().next().is_some_and(plain)
        && name
            .bytes()
            .all(|b| plain(b) || matches!(b, b'-' | b'_' | b'.'))
}

/// The rule on the TARGET: no run and no bot writes a profile, by whatever command (`profile.update`, a generic `value.set`,
/// an import, a restore, a revert). The store of the kind `Profile` calls this for EVERY write before it changes anything,
/// with the sender of the command the module is handed ([`Stamped::who`](super::Stamped::who) of `ModuleCore::apply`).
///
/// # Errors
/// `forbidden` 403: the connection belongs to a run, or the sender is not a person.
#[allow(clippy::result_large_err)]
pub fn refuse_profile_write(who: &Context) -> Result<(), Refusal> {
    if !who.in_person() {
        return Err(Refusal::saying(
            &kinds::FORBIDDEN,
            "a profile is changed by a person only, never by a run",
        ));
    }
    Ok(())
}

/// Pattern: Strategy in a Registry - what a profile is for ([`Keyed::key`]: `settings`, `tests`, `run`, `trust`).
/// The store asks the subject BEFORE it keeps a profile; a profile no subject accepts is not stored.
/// Before that, for every write of the kind `Profile`, the store asks [`refuse_profile_write`]: the subject never sees a write of a run.
pub trait ProfileSubject: Keyed + Send + Sync {
    /// Whether `profile` (the tree of the stored object) is a valid profile of this subject.
    ///
    /// # Errors
    /// `bad-arguments`: a field is missing or does not fit; `forbidden`: it would widen a hard limit (a profile only narrows).
    #[allow(clippy::result_large_err)]
    fn check(&self, profile: &Node) -> Result<(), Refusal>;

    /// The profiles this subject brings itself: the ones of its standard file (`tests`: the nextest profiles) or of its package
    /// (`run`: `sealed`, `session`; `trust`: the shipped levels). One [`Node`] per profile, kind `Profile`, id = the name.
    /// The default brings none.
    ///
    /// They are READ-ONLY: the store shows them beside the stored ones and refuses every write under one of their names
    /// (a person copies one under a new name to change it), so a stored profile never stands in front of a shipped one.
    /// The store does not copy them into its own records - the subject stays the one place they come from.
    /// A record that was stored BEFORE an update brought a shipped profile of the same name: on read the shipped one wins,
    /// the stored one is never used and never offered, and it is reported, so a person can rename it.
    /// What a subject brings is data too (for `tests` a file in the work tree): the store runs
    /// [`check`](ProfileSubject::check) on every shipped profile as on a stored one; one that fails is not offered and is named.
    ///
    /// # Errors
    /// `unavailable`: the place they come from cannot be read. The store then does not know the shipped names, so it
    /// offers NO profile of this subject at all - shipped or stored - and refuses every write for the subject, and says
    /// so. A stored profile is never the only one of a name that may be a shipped one.
    fn shipped(&self) -> Reply<'_, Vec<Node>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

/// Pattern: Port (read side of a Repository) - where the receiving end of the link reads the permit of a run's profile.
/// The subject `run` stands behind it. A profile that is unknown or cannot be read is a refusal, never [`Permit::empty`] by
/// silence and never "no profile": the caller refuses the command.
/// What it reads is safe from the run it limits: the store behind it refuses every write that [`refuse_profile_write`] refuses.
pub trait Permits {
    /// The permit of `profile`.
    fn permit<'a>(&'a self, profile: &'a ProfileRef) -> Reply<'a, Permit>;
}
