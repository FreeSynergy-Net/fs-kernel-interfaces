//! What a rule of a kind says.
//!
//! Pattern: Result Object - the answer carries what it is about. The names and the shape follow the decision standard
//! (`Ruling<Yes, No>`): once that crate is in, [`KindRuling`] is `Ruling<Warnings, Lacking>` and this enum goes.

use fs_types::{Date, Link, Text};

use crate::TextKey;

/// Pattern: Result Object - yes (with what follows from it) or no (with what is lacking). Closed.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KindRuling {
    /// The step may happen; the warnings say what follows (empty: nothing to say).
    Yes(Warnings),
    /// The step may not happen.
    No(Lacking),
}

impl KindRuling {
    /// Both rulings together, THE one place they are combined: any no is a no and keeps all that is lacking; two yes
    /// keep all warnings.
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Yes(a), Self::Yes(b)) => Self::Yes(a.joined(b)),
            (Self::No(a), Self::No(b)) => Self::No(a.joined(b)),
            (Self::No(lacking), Self::Yes(_)) | (Self::Yes(_), Self::No(lacking)) => {
                Self::No(lacking)
            }
        }
    }
}

/// Pattern: Value Object - the consequences a yes carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Warnings(Vec<Consequence>);

impl Warnings {
    /// These warnings and `consequence`.
    #[must_use]
    pub fn and(mut self, consequence: Consequence) -> Self {
        self.0.push(consequence);
        self
    }

    /// These warnings, then those of `other`.
    #[must_use]
    pub fn joined(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }

    /// The consequences, in the order they were added.
    pub fn iter(&self) -> impl Iterator<Item = &Consequence> {
        self.0.iter()
    }

    /// Whether there is nothing to warn about.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Pattern: Value Object - what is lacking for a no; never empty, a no always says why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacking {
    first: Missing,
    more: Vec<Missing>,
}

impl Lacking {
    /// `missing` is lacking.
    #[must_use]
    pub fn of(missing: Missing) -> Self {
        Self {
            first: missing,
            more: Vec::new(),
        }
    }

    /// And `missing` as well.
    #[must_use]
    pub fn and(mut self, missing: Missing) -> Self {
        self.more.push(missing);
        self
    }

    /// What is lacking here, then what is lacking in `other`.
    #[must_use]
    pub fn joined(mut self, other: Self) -> Self {
        self.more.push(other.first);
        self.more.extend(other.more);
        self
    }

    /// All that is lacking, in the order it was added.
    pub fn iter(&self) -> impl Iterator<Item = &Missing> {
        std::iter::once(&self.first).chain(&self.more)
    }
}

/// Pattern: Value Object - one thing that is lacking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing(TextKey);

impl Missing {
    /// The thing the text `what` names.
    #[must_use]
    pub fn named(what: TextKey) -> Self {
        Self(what)
    }

    /// The text a person reads.
    #[must_use]
    pub fn text(&self) -> &TextKey {
        &self.0
    }
}

/// Pattern: Value Object - what follows from a step, with where that is said and as of when. Nobody reads it as legal
/// advice: it is [`LawyerCheck::NotChecked`] unless it is said otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consequence {
    text: TextKey,
    source: Option<Source>,
    check: LawyerCheck,
}

impl Consequence {
    /// The consequence the text `text` names; no source, not checked.
    #[must_use]
    pub fn named(text: TextKey) -> Self {
        Self {
            text,
            source: None,
            check: LawyerCheck::NotChecked,
        }
    }

    /// Where it is said.
    #[must_use]
    pub fn from_source(mut self, source: Source) -> Self {
        self.source = Some(source);
        self
    }

    /// A lawyer has checked it.
    #[must_use]
    pub fn checked_by_lawyer(mut self) -> Self {
        self.check = LawyerCheck::Checked;
        self
    }

    /// The text a person reads.
    #[must_use]
    pub fn text(&self) -> &TextKey {
        &self.text
    }

    /// Where it is said, if it says.
    #[must_use]
    pub fn source(&self) -> Option<&Source> {
        self.source.as_ref()
    }

    /// Whether a lawyer has checked it.
    #[must_use]
    pub fn check(&self) -> LawyerCheck {
        self.check
    }
}

/// Pattern: Value Object - whether a lawyer has checked a statement. Closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawyerCheck {
    /// Nobody has.
    NotChecked,
    /// A lawyer has.
    Checked,
}

/// Pattern: Value Object - where something is said (`BGB § 73`), and the day the source was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    citation: Text,
    as_of: Date,
    link: Option<Link>,
}

impl Source {
    /// `citation`, read on `as_of`.
    #[must_use]
    pub fn new(citation: Text, as_of: Date) -> Self {
        Self {
            citation,
            as_of,
            link: None,
        }
    }

    /// Where it can be read.
    #[must_use]
    pub fn at(mut self, link: Link) -> Self {
        self.link = Some(link);
        self
    }

    /// The citation.
    #[must_use]
    pub fn citation(&self) -> &Text {
        &self.citation
    }

    /// The day it was read.
    #[must_use]
    pub fn as_of(&self) -> &Date {
        &self.as_of
    }

    /// Where it can be read, if known.
    #[must_use]
    pub fn link(&self) -> Option<&Link> {
        self.link.as_ref()
    }
}
