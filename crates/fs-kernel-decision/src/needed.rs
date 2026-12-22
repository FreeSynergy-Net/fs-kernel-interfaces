//! One thing a decision waits for.
//!
//! Pattern: Value Object over a closed set - a thing is named either by a word or by a kind (a time is
//! [`Pending::until`](crate::Pending::until)); the distinction stands only in this file.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use fs_kernel_types::contract_name::KindName;
use fs_kernel_types::{Text, TextObject};

use crate::NeedKey;

/// The word of facts that could not be read.
const UNREADABLE: NeedKey = NeedKey::fixed("unreadable");

/// How the thing is named.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Name {
    Key(NeedKey),
    Kind(KindName),
}

/// Pattern: Value Object - one thing a decision waits for: a fact (`ballots.closed`), an act (`holder.confirm`), a change
/// of a kind of object (`Membership`), or [`unreadable`](Needed::unreadable) facts.
///
/// It may carry the sentence that tells a reader what is asked ([`Needed::with_said`]); the sentence is for showing and
/// is NOT part of the identity: two needs are equal when they wait for the same thing.
#[derive(Clone, Debug)]
pub struct Needed {
    name: Name,
    said: Option<TextObject<Text>>,
}

impl PartialEq for Needed {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Needed {}

impl Hash for Needed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl PartialOrd for Needed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Needed {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.cmp(&other.name)
    }
}

impl Needed {
    /// The fact or act named `key`.
    #[must_use]
    pub fn of(key: NeedKey) -> Self {
        Self {
            name: Name::Key(key),
            said: None,
        }
    }

    /// A change of an object of `kind`. The name of a kind is kept as it is: its case counts.
    #[must_use]
    pub fn change_of(kind: KindName) -> Self {
        Self {
            name: Name::Kind(kind),
            said: None,
        }
    }

    /// The facts could not be read: ask again when they can be. What a rule answers instead of guessing.
    #[must_use]
    pub fn unreadable() -> Self {
        Self::of(UNREADABLE)
    }

    /// The same need with the sentence that asks it, for the reader (the question of a confirmation).
    #[must_use]
    pub fn with_said(mut self, said: TextObject<Text>) -> Self {
        self.said = Some(said);
        self
    }

    /// The sentence that asks it, if one was given.
    #[must_use]
    pub fn said(&self) -> Option<&TextObject<Text>> {
        self.said.as_ref()
    }

    /// The word to wait on, if this is a fact or an act.
    #[must_use]
    pub fn key(&self) -> Option<&NeedKey> {
        match &self.name {
            Name::Key(key) => Some(key),
            Name::Kind(_) => None,
        }
    }

    /// The kind to watch, if this is a change of a kind.
    #[must_use]
    pub fn kind(&self) -> Option<&KindName> {
        match &self.name {
            Name::Kind(kind) => Some(kind),
            Name::Key(_) => None,
        }
    }
}
