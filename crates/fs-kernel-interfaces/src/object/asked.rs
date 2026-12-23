//! The two steps between a permit and the go-ahead for one command.
//!
//! Pattern: Typestate (a token only the check can make) - [`Permit::check`](super::Permit::check) gives an [`Asked`], which is NOT
//! the go-ahead; the go-ahead is a [`Cleared`], and only [`Asked::answered`] makes one. So the conditions of a permit cannot be
//! forgotten: the receiving end of the link dispatches a stamp with a profile only against a `Cleared`. Deviation: none.

use crate::module::kinds;
use crate::module::{Invocation, Refusal};

use super::{Answer, ConditionSpec, ProfileRef, Stamped};

/// Pattern: Typestate - the command is listed and inside the budget; the conditions are still to ask. Not a go-ahead.
#[derive(Debug)]
#[must_use = "this is not the go-ahead: ask the conditions and call `answered`"]
pub struct Asked<'a> {
    profile: ProfileRef,
    command: String,
    /// [`Invocation::canonical`] of what was checked: key, record, arguments and expectation.
    checked: Vec<u8>,
    conditions: &'a [ConditionSpec],
}

impl<'a> Asked<'a> {
    /// Only the permit makes this.
    pub(super) fn new(
        profile: ProfileRef,
        what: &Invocation,
        conditions: &'a [ConditionSpec],
    ) -> Self {
        Self {
            profile,
            command: what.command.clone(),
            checked: what.canonical(),
            conditions,
        }
    }

    /// The conditions to ask, in the order the answers are expected.
    #[must_use]
    pub fn conditions(&self) -> &'a [ConditionSpec] {
        self.conditions
    }

    /// The go-ahead, from one answer per condition in the same order. A permit without conditions takes no answers: ONE path.
    ///
    /// # Errors
    /// `forbidden` 403: an answer is missing or too many, or one is not `Yes` (`Open` counts as `No`: fail closed).
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn answered(self, answers: &[Answer]) -> Result<Cleared, Refusal> {
        let all_yes = answers.len() == self.conditions.len()
            && answers.iter().all(|answer| *answer == Answer::Yes);
        if !all_yes {
            return Err(outside(&self.profile, "condition"));
        }
        Ok(Cleared {
            profile: self.profile,
            command: self.command,
            checked: self.checked,
        })
    }
}

/// Pattern: Typestate (token) - this ONE command may go on under its profile. Made only by [`Asked::answered`]; not `Clone`, so
/// one check clears one command, and it says which one (card S32): the key AND what it was asked about
/// ([`Invocation::canonical`]). The kind of object and the step are not part of those bytes.
#[derive(Debug)]
#[must_use = "the go-ahead is what the receiving end asks for before it dispatches"]
pub struct Cleared {
    profile: ProfileRef,
    command: String,
    /// [`Invocation::canonical`] of what was checked: key, record, arguments and expectation.
    checked: Vec<u8>,
}

impl Cleared {
    /// The profile the command was cleared under.
    #[must_use]
    pub fn profile(&self) -> &ProfileRef {
        &self.profile
    }

    /// The command key that was cleared. The receiving end dispatches only a stamp this go-ahead fits
    /// ([`Cleared::is_for`]): a go-ahead for one command never lets another one through.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Whether this go-ahead is for `sent`: the same profile, and the same command key, record, arguments and
    /// expectation. A go-ahead for record A does not clear record B.
    #[must_use]
    pub fn is_for(&self, sent: &Stamped) -> bool {
        sent.profile() == Some(&self.profile) && sent.command().what.canonical() == self.checked
    }
}

/// The refusal "outside profile `<name>`", with the part that refused.
pub(super) fn outside(profile: &ProfileRef, part: &str) -> Refusal {
    Refusal::saying(
        &kinds::FORBIDDEN,
        &format!("outside profile `{}`: {part}", profile.name()),
    )
}
