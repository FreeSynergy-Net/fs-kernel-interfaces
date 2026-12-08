//! One thing a decision waits for.
//!
//! Pattern: Value Object.

use fs_types::contract_name::CheckedName;

use crate::NeedKey;

/// The word of facts that could not be read.
const UNREADABLE: &str = "unreadable";

/// Pattern: Value Object - one thing a decision waits for: a fact (`ballots.closed`), an act (`holder.confirm`), a change,
/// or [`unreadable`](Needed::unreadable) facts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Needed {
    key: NeedKey,
}

impl Needed {
    /// The thing named `key`.
    #[must_use]
    pub fn of(key: NeedKey) -> Self {
        Self { key }
    }

    /// The facts could not be read: ask again when they can be. What a rule answers instead of guessing.
    ///
    /// # Panics
    /// Never: the word is a constant of this crate and has the form of a key (held by a test).
    #[must_use]
    pub fn unreadable() -> Self {
        Self::of(NeedKey::parse(UNREADABLE).expect("a constant key"))
    }

    /// The word to wait on.
    #[must_use]
    pub fn key(&self) -> &NeedKey {
        &self.key
    }
}
