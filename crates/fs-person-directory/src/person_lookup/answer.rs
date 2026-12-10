//! The answer of `PersonLookup::find_by_address`.
//!
//! Pattern: Value Object (a closed three-way answer; the decision over several matches lives only here).

use crate::person_directory_v1::{PersonRef, PersonView};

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
    pub fn from_views(mut views: Vec<PersonView>) -> Self {
        match views.len() {
            0 => Self::NotKnown,
            1 => views
                .pop()
                .map_or(Self::NotKnown, |v| Self::Found(v.person)),
            _ => Self::Ambiguous,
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
