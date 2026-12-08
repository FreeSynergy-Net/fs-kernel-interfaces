//! Which actors a reference may point at.
//!
//! Pattern: Specification - a filter is an object that says for itself whether a kind fits.

use std::collections::BTreeSet;

use crate::{AbilityKey, ResolvedKind};

/// Pattern: Value Object - yes, no, or the kind is unknown (its package is not there). Only yes lets anything through.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Held {
    /// It holds.
    Yes,
    /// It does not.
    No,
    /// Nobody can say: the kind is unknown.
    Unknown,
}

impl Held {
    /// Whether it is a yes. Fail closed: unknown is not.
    #[must_use]
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}

impl From<bool> for Held {
    fn from(holds: bool) -> Self {
        if holds { Self::Yes } else { Self::No }
    }
}

/// Pattern: Specification - the abilities a kind must all have and must none have; empty fits any known kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActorFilter {
    all_of: BTreeSet<AbilityKey>,
    none_of: BTreeSet<AbilityKey>,
}

impl ActorFilter {
    /// Also needs `ability`.
    #[must_use]
    pub fn needing(mut self, ability: AbilityKey) -> Self {
        self.all_of.insert(ability);
        self
    }

    /// Also shuts out `ability`.
    #[must_use]
    pub fn without(mut self, ability: AbilityKey) -> Self {
        self.none_of.insert(ability);
        self
    }

    /// Whether `kind` fits.
    #[must_use]
    pub fn fits(&self, kind: &ResolvedKind) -> Held {
        Held::from(
            self.all_of.iter().all(|a| kind.has(a).is_yes())
                && !self.none_of.iter().any(|a| kind.has(a).is_yes()),
        )
    }
}
