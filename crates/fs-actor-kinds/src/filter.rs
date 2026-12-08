//! Which actors a reference may point at.
//!
//! Pattern: Specification - a filter is an object that says for itself whether a kind fits.

use std::collections::BTreeSet;

use fs_kernel_decision::Answer;

use crate::{AbilityKey, ResolvedKind};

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
    pub fn fits(&self, kind: &ResolvedKind) -> Answer {
        let needed = self.all_of.iter().map(|ability| kind.has(ability));
        let shut_out = self.none_of.iter().map(|ability| kind.has(ability).not());
        needed.chain(shut_out).fold(Answer::Yes, Answer::and)
    }
}
