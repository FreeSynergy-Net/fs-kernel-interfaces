//! The answer of `PersonLookup::find_by_address`.
//!
//! Pattern: Value Object (a closed three-way answer; the decision over several matches lives only here).

use crate::person_directory_v1::{ContactAddress, Error, PersonRef, PersonView, Result};

/// Who an address belongs to, as far as the directory can say it without guessing.
///
/// Fails closed: a consumer that gets `Ambiguous` must not pick a person on its own (for example to send an
/// invitation); it asks the human or proposes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddressMatch {
    /// Exactly one entry has this address.
    Found(PersonRef),
    /// No entry has this address.
    NotKnown,
    /// More than one entry has this address (for example a profile and a person, or a `Proposed` and a `Confirmed`
    /// entry). Nothing is picked: the directory's own order (`Confirmed` first, then oldest) is a sort order for
    /// lists, not a statement that the first entry is THE answer.
    Ambiguous,
}

impl AddressMatch {
    /// Decide from the entries the directory returned for one address: none is `NotKnown`, exactly one is
    /// `Found`, anything more is `Ambiguous` (the first entry is never taken).
    #[must_use]
    pub fn from_views(views: Vec<PersonView>) -> Self {
        Self::from_persons(views.into_iter().map(|v| v.person).collect())
    }

    /// The same decision for providers that hold bare references (fakes): none is `NotKnown`, exactly one is
    /// `Found`, anything more is `Ambiguous`. The ONE place that counts.
    #[must_use]
    pub fn from_persons(mut persons: Vec<PersonRef>) -> Self {
        match persons.len() {
            0 => Self::NotKnown,
            1 => persons.pop().map_or(Self::NotKnown, Self::Found),
            _ => Self::Ambiguous,
        }
    }

    /// What `PersonLookup::propose` needs from the answer for `address`: the existing person (`Some`), nothing yet
    /// (`None`: create a `Proposed` entry), or a refusal when the address is `Ambiguous` (never a pick, never a
    /// new entry).
    ///
    /// # Errors
    /// `Error::AmbiguousAddress` when more than one entry has the address.
    pub fn existing_for(self, address: &ContactAddress) -> Result<Option<PersonRef>> {
        match self {
            Self::Found(person) => Ok(Some(person)),
            Self::NotKnown => Ok(None),
            Self::Ambiguous => Err(Error::AmbiguousAddress(address.clone())),
        }
    }

    /// The person, only when the answer is `Found`.
    #[must_use]
    pub fn found(&self) -> Option<&PersonRef> {
        match self {
            Self::Found(person) => Some(person),
            Self::NotKnown | Self::Ambiguous => None,
        }
    }
}
