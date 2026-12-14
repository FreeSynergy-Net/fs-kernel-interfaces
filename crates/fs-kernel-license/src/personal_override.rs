//! A person's own override of a license.
//!
//! Pattern: Value Object - what one person was granted by their own claim, and whether it travels.

use crate::{Action, Claim, PersonProfileRef};

/// How far an override reaches (a closed set: it stays with its person, or it may be passed on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Stays with the person; export and share paths ignore it.
    Personal,
    /// The claim itself says it may be passed on; export paths take it as a permission of the source.
    PassedOn,
}

/// Pattern: Value Object - a claim by which ONE person is allowed some actions beyond the license (a licensor's letter,
/// a purchase), the actions, and its [`Reach`].
#[derive(Clone, Debug, PartialEq)]
pub struct Override {
    claim: Claim,
    holder: PersonProfileRef,
    grants: Vec<Action>,
    reach: Reach,
}

impl Override {
    /// The override by `claim` that lets `holder` do `grants`, reaching as far as `reach`.
    #[must_use]
    pub fn new(claim: Claim, holder: PersonProfileRef, grants: Vec<Action>, reach: Reach) -> Self {
        Self {
            claim,
            holder,
            grants,
            reach,
        }
    }

    /// The claim it stands on.
    #[must_use]
    pub fn claim(&self) -> &Claim {
        &self.claim
    }

    /// Whom it is for.
    #[must_use]
    pub fn holder(&self) -> &PersonProfileRef {
        &self.holder
    }

    /// What it grants.
    #[must_use]
    pub fn grants(&self) -> &[Action] {
        &self.grants
    }

    /// How far it reaches.
    #[must_use]
    pub fn reach(&self) -> Reach {
        self.reach
    }

    /// Whether it may be passed on with an export.
    #[must_use]
    pub(crate) fn passes_on(&self) -> bool {
        self.reach == Reach::PassedOn
    }

    /// Whether it lets `who` do `action`.
    #[must_use]
    pub(crate) fn lets(&self, who: &PersonProfileRef, action: &Action) -> bool {
        &self.holder == who && self.grants.contains(action)
    }
}
