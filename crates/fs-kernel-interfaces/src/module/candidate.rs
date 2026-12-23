//! The records a person may choose for a reference, as their owner answers.
//!
//! Pattern: Value Object - one shape for the owner (read door) and for every asker (hosts, pickers). Asking and "not there
//! yet" are the host's business and not here.

use super::{Named, RecordId};

/// Pattern: Value Object - a record that may be chosen: its id and the name the person is given. Only a shown name makes a
/// candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    id: RecordId,
    named: Named,
}

impl Candidate {
    /// `None` unless `named` is a shown name: what is gone or not shown is never offered.
    #[must_use]
    pub fn new(id: RecordId, named: Named) -> Option<Self> {
        matches!(named, Named::Shown { .. }).then_some(Self { id, named })
    }

    /// The id the command writes.
    #[must_use]
    pub const fn id(&self) -> &RecordId {
        &self.id
    }

    /// The name, always [`Named::Shown`] (with `detail` and the `asker` mark, "choose me").
    #[must_use]
    pub const fn named(&self) -> &Named {
        &self.named
    }
}

/// Whether a page of candidates is all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// Nobody else fits.
    Complete,
    /// More fit than were asked for.
    More,
}

/// Pattern: Value Object - why an owner without search for a type gave its list: the word id (MF2) of the reason it declares
/// for the absent function (`task.absent.search`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbsentReason(String);

impl AbsentReason {
    /// The word id as the declaration says it; `None` for an empty one.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        (!word.is_empty()).then(|| Self(word.to_owned()))
    }

    /// The word id, for the wire and for the text catalog.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - one answer of an owner to "whom may I choose".
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CandidatePage {
    /// In the rank of the owner.
    pub items: Vec<Candidate>,
    /// Whether there are more.
    pub rest: Rest,
    /// Set when the owner has no search for the type and these are its list, unfiltered. The picker says it.
    pub listed: Option<AbsentReason>,
}

impl CandidatePage {
    /// A searched page.
    #[must_use]
    pub fn new(items: Vec<Candidate>, rest: Rest) -> Self {
        Self {
            items,
            rest,
            listed: None,
        }
    }

    /// The same page, as the list of an owner without search.
    #[must_use]
    pub fn listed_because(mut self, why: AbsentReason) -> Self {
        self.listed = Some(why);
        self
    }
}
