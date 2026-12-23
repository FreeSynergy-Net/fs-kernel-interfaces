//! Which fields are given away.
//!
//! Pattern: Value Object with a meet (set intersection) - what a person gives away is the overlap of the owner's setting (the
//! maximum) and what the form asks for. Deviation: none.

use std::collections::BTreeSet;

/// Pattern: Value Object - a set of field names (dotted, of the module), or "everything".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Disclosure {
    everything: bool,
    fields: BTreeSet<String>,
}

impl Disclosure {
    /// Every field (an owner who limits nothing; a caller who asks for all).
    #[must_use]
    pub fn everything() -> Self {
        Self {
            everything: true,
            fields: BTreeSet::new(),
        }
    }

    /// Only `fields`. Empty = nothing (the `Default`: fail closed).
    #[must_use]
    pub fn only<I, S>(fields: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            everything: false,
            fields: fields.into_iter().map(Into::into).collect(),
        }
    }

    /// The overlap of `self` and `other`: what both allow.
    #[must_use]
    pub fn meet(&self, other: &Self) -> Self {
        if self.everything {
            return other.clone();
        }
        if other.everything {
            return self.clone();
        }
        Self::only(self.fields.intersection(&other.fields).cloned())
    }

    /// Whether `field` is given.
    #[must_use]
    pub fn shows(&self, field: &str) -> bool {
        self.everything || self.fields.contains(field)
    }
}
