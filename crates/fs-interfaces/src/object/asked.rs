//! The two steps between a permit and the go-ahead for one command.
//!
//! Pattern: Typestate (a token only the check can make) - [`Permit::check`](super::Permit::check) gives an [`Asked`], which is NOT
//! the go-ahead; the go-ahead is a [`Cleared`], and only [`Asked::answered`] makes one. So the conditions of a permit cannot be
//! forgotten: the receiving end of the link dispatches a stamp with a profile only against a `Cleared`. Deviation: none.

use crate::module::Refusal;

use super::{Answer, ConditionSpec, ProfileRef};

/// Pattern: Typestate - the command is listed and inside the budget; the conditions are still to ask. Not a go-ahead.
#[derive(Debug)]
#[must_use = "this is not the go-ahead: ask the conditions and call `answered`"]
pub struct Asked<'a> {
    profile: ProfileRef,
    conditions: &'a [ConditionSpec],
}

impl<'a> Asked<'a> {
    /// Only the permit makes this.
    pub(super) fn new(profile: ProfileRef, conditions: &'a [ConditionSpec]) -> Self {
        Self {
            profile,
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
        })
    }
}

/// Pattern: Typestate (token) - this ONE command may go on under its profile. Made only by [`Asked::answered`]; not `Clone`, so
/// one check clears one command.
#[derive(Debug)]
#[must_use = "the go-ahead is what the receiving end asks for before it dispatches"]
pub struct Cleared {
    profile: ProfileRef,
}

impl Cleared {
    /// The profile the command was cleared under.
    #[must_use]
    pub fn profile(&self) -> &ProfileRef {
        &self.profile
    }
}

/// The refusal "outside profile `<name>`", with the part that refused.
pub(super) fn outside(profile: &ProfileRef, part: &str) -> Refusal {
    Refusal::of(
        "forbidden",
        403,
        &format!("outside profile `{}`: {part}", profile.name()),
    )
}
