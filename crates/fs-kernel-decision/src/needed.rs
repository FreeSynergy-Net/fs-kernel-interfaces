//! One thing a decision waits for.
//!
//! Pattern: Value Object over a closed set - a thing is named either by a word or by a kind (a time is
//! [`Pending::until`](crate::Pending::until)); the distinction stands only in this file.

use fs_types::contract_name::KindName;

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
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Needed {
    name: Name,
}

impl Needed {
    /// The fact or act named `key`.
    #[must_use]
    pub fn of(key: NeedKey) -> Self {
        Self {
            name: Name::Key(key),
        }
    }

    /// A change of an object of `kind`. The name of a kind is kept as it is: its case counts.
    #[must_use]
    pub fn change_of(kind: KindName) -> Self {
        Self {
            name: Name::Kind(kind),
        }
    }

    /// The facts could not be read: ask again when they can be. What a rule answers instead of guessing.
    #[must_use]
    pub fn unreadable() -> Self {
        Self::of(UNREADABLE)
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
