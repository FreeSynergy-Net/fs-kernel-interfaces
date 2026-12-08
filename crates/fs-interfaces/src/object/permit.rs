//! What a run may do.
//!
//! Pattern: Specification as a Value Object with a meet (overlap) - the same shape as [`Disclosure`](super::Disclosure): a person
//! has rights, a run has a permit, and what the run may do is the overlap. Deviation: it also carries limits (the [`Budget`]).
//! A permit only ever narrows: it is built once, has no setters, and [`Permit::meet`] never yields more than either side. It never
//! grants what the declared access of a command or the rules of the module refuse; it is asked between those two.

use crate::module::kinds;
use std::collections::BTreeSet;

use crate::module::Refusal;

use super::asked::outside;
use super::{Asked, Budget, CheckedName, CommandKey, ConditionSpec, Stamped, Used};

/// The command keys no permit can list. Second line only: the rule itself sits on the target
/// ([`refuse_profile_write`](super::refuse_profile_write)), because a profile is also reachable by generic write commands.
const PROFILE_COMMANDS: &str = "profile.";

/// Pattern: Value Object - the command keys a run may send, the conditions that must hold, and its limits.
/// The `Default` is [`Permit::empty`]: nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Permit {
    commands: BTreeSet<CommandKey>,
    conditions: Vec<ConditionSpec>,
    budget: Budget,
}

impl Permit {
    /// The permit that allows nothing: what an AI or machine seat without a profile has.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The command keys `commands`, while EVERY one of `conditions` is `Yes`, inside `budget`.
    /// No conditions = no further condition (the list of commands is the gate, not this list).
    ///
    /// # Errors
    /// `bad-arguments`: a key is a `profile.` command. (Empty keys and wildcards cannot be a [`CommandKey`]; a stored
    /// list is parsed where it is read.)
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn of(
        commands: impl IntoIterator<Item = CommandKey>,
        conditions: Vec<ConditionSpec>,
        budget: Budget,
    ) -> Result<Self, Refusal> {
        let commands: BTreeSet<CommandKey> = commands.into_iter().collect();
        if commands
            .iter()
            .any(|key| key.as_str().starts_with(PROFILE_COMMANDS))
        {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a permit lists plain command keys, and never a profile command",
            ));
        }
        Ok(Self {
            commands,
            conditions,
            budget,
        })
    }

    /// The overlap of `self` and `other`: the commands both list, the conditions of both, the smaller budget.
    /// A run that starts another run passes `own.meet(asked)`: the child gets the same or less.
    #[must_use]
    pub fn meet(&self, other: &Self) -> Self {
        let mut conditions = self.conditions.clone();
        for condition in &other.conditions {
            if !conditions.contains(condition) {
                conditions.push(condition.clone());
            }
        }
        Self {
            commands: self
                .commands
                .intersection(&other.commands)
                .cloned()
                .collect(),
            conditions,
            budget: self.budget.meet(&other.budget),
        }
    }

    /// Whether the command `key` is listed.
    #[must_use]
    pub fn lists(&self, key: &str) -> bool {
        self.commands.contains(key)
    }

    /// The limits.
    #[must_use]
    pub fn budget(&self) -> &Budget {
        &self.budget
    }

    /// The part of the check that needs no reading: is `sent` listed, and is `used` inside the budget?
    /// The answer is an [`Asked`], NOT the go-ahead: the caller asks its conditions and gets the go-ahead from
    /// [`Asked::answered`]. The name of the profile is read from the stamp, never handed in.
    ///
    /// # Errors
    /// `forbidden` 403: the stamp carries no profile, the command is outside the permit, or the budget is used up.
    #[allow(clippy::result_large_err)]
    pub fn check(&self, sent: &Stamped, used: &Used) -> Result<Asked<'_>, Refusal> {
        let Some(profile) = sent.profile() else {
            return Err(Refusal::saying(
                &kinds::FORBIDDEN,
                "outside profile: no profile",
            ));
        };
        let key = &sent.command().what.command;
        if !self.lists(key) {
            return Err(outside(profile, "command"));
        }
        if !self.budget.covers(used) {
            return Err(outside(profile, "budget"));
        }
        Ok(Asked::new(
            profile.clone(),
            &sent.command().what,
            &self.conditions,
        ))
    }
}
