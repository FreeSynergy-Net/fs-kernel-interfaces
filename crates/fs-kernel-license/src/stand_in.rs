//! Two shared value objects of `fs-types` that are not released yet.
//!
//! Pattern: Value Object - the same shape as `fs_types::PersonProfileRef` and `fs_types::Provenance` (kit branch
//! `unreviewed/lc-provenance` of `fs-kernel-types`). Deviation: a copy, only until the next `fs-types` is released;
//! then this file is replaced by `pub use fs_types::{Origin, PersonProfileRef, Provenance};` and nothing else changes
//! (card C-LC2).

use fs_types::Reference;

/// A reference to one person profile (what someone shows), never to the person's account.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonProfileRef(Reference);

impl PersonProfileRef {
    /// The reference to the profile with this IRI.
    #[must_use]
    pub fn new(id: Reference) -> Self {
        Self(id)
    }

    /// The IRI of the profile.
    #[must_use]
    pub fn id(&self) -> &Reference {
        &self.0
    }
}

/// How a fact reached us.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// Delivered over a connection.
    Connection,
    /// Read from a file.
    File,
    /// Made by the person themselves.
    MadeByMe,
    /// Came with joining a group.
    GroupJoin,
}

/// Where a fact came from: an [`Origin`] and, except for `MadeByMe`, the place.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Provenance {
    origin: Origin,
    place: Option<Reference>,
}

impl Provenance {
    /// Came over the connection `place`.
    #[must_use]
    pub fn connection(place: Reference) -> Self {
        Self {
            origin: Origin::Connection,
            place: Some(place),
        }
    }

    /// Was read from the file `place`.
    #[must_use]
    pub fn file(place: Reference) -> Self {
        Self {
            origin: Origin::File,
            place: Some(place),
        }
    }

    /// Came with joining the group `place`.
    #[must_use]
    pub fn group_join(place: Reference) -> Self {
        Self {
            origin: Origin::GroupJoin,
            place: Some(place),
        }
    }

    /// Was made by the person themselves.
    #[must_use]
    pub fn made_by_me() -> Self {
        Self {
            origin: Origin::MadeByMe,
            place: None,
        }
    }

    /// How the fact reached us.
    #[must_use]
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// The place; `None` exactly for `MadeByMe`.
    #[must_use]
    pub fn place(&self) -> Option<&Reference> {
        self.place.as_ref()
    }
}
