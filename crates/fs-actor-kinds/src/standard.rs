//! The two closed sets a kind names: where its actors live, and what they are in `ActivityStreams` 2.0.
//!
//! Pattern: Value Object - two closed sets; a `match` over them stands in this file only.

/// Pattern: Value Object - the ONE home module of an actor, its source of truth. Closed: person or group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Home {
    /// The person module.
    Person,
    /// The group module.
    Group,
}

/// Pattern: Value Object - the actor types of `ActivityStreams` 2.0 (the closed set of the vocabulary).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum As2Actor {
    /// `Application`.
    Application,
    /// `Group`.
    Group,
    /// `Organization`.
    Organization,
    /// `Person`.
    Person,
    /// `Service`.
    Service,
}

impl As2Actor {
    /// The type name of the vocabulary, for the outer edge only.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Application => "Application",
            Self::Group => "Group",
            Self::Organization => "Organization",
            Self::Person => "Person",
            Self::Service => "Service",
        }
    }

    /// The type of a word; `None` for every other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [
            Self::Application,
            Self::Group,
            Self::Organization,
            Self::Person,
            Self::Service,
        ]
        .into_iter()
        .find(|actor| actor.word() == word)
    }
}
