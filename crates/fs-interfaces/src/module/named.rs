//! What the owner of a record answers when somebody who holds only its id asks what it is called.
//!
//! Pattern: Value Object - the answer of the Proxy "reference by name": a reference field holds the id, the name is
//! asked of the owner of the target kind and never stored beside the id. Reading it (the read door) and drawing it are
//! not here.

/// Pattern: Value Object - the name of one referenced record as the asking person may know it.
///
/// There is no variant for "unknown id": hidden, not allowed and not existing are the SAME answer ([`Named::NotShown`]),
/// so nobody learns from it whether a record exists (the rule of `object::proof`). What only a host knows (still loading,
/// no module owns the kind) is not an answer of an owner and is not here.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Named {
    /// The asking person is given the name. Build it with [`Named::shown`].
    #[non_exhaustive]
    Shown {
        /// The value of the field the owner declares as the name of the kind. Never the id.
        name: String,
        /// A second line that tells records with the same name apart; the owner sends only what the person may see.
        detail: Option<String>,
        /// This is the record of the asking person ("choose me").
        asker: bool,
    },
    /// The record was deleted (`Tombstone` of `ActivityStreams` 2), and the person may know that.
    Gone,
    /// No name for this person: hidden field, no right, or unknown.
    NotShown,
}

impl Named {
    /// A shown name, without a detail line and not the asker's own record.
    #[must_use]
    pub fn shown(name: impl Into<String>) -> Self {
        let _ = name.into();
        todo!("RN-1 part 2")
    }

    /// The same answer with a detail line. [`Named::Gone`] and [`Named::NotShown`] stay as they are: they never carry text.
    #[must_use]
    pub fn with_detail(self, detail: impl Into<String>) -> Self {
        let _ = detail.into();
        todo!("RN-1 part 2")
    }

    /// The same answer, marked as the asking person's own record. [`Named::Gone`] and [`Named::NotShown`] stay as they are.
    #[must_use]
    pub fn of_asker(self) -> Self {
        todo!("RN-1 part 2")
    }
}
