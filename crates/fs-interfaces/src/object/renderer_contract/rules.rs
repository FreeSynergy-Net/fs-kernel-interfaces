//! Pattern: Value Object (the rules of one kind and of one value, as the data file states them).

use super::{ContractProblem, ValuePath};
use crate::object::KindName;

/// Pattern: Value Object - what a value is, in the closed set the data file may use (a `match` over it stands in ONE place: the
/// reader). The value itself stays text on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueShape {
    /// A UTC time as RFC 3339 text.
    Instant,
    /// A time zone name.
    Zone,
    /// Free text.
    Text,
    /// An ISO 8601 duration (may be negative).
    Duration,
    /// A whole number 0..100 as text.
    Percent,
    /// `true` or `false`.
    Flag,
    /// The identity of an object.
    Uid,
    /// One of the words the value rule lists.
    Word,
}

impl ValueShape {
    pub(super) fn parse(word: &str) -> Result<Self, ContractProblem> {
        Ok(match word {
            "instant" => Self::Instant,
            "zone" => Self::Zone,
            "text" => Self::Text,
            "duration" => Self::Duration,
            "percent" => Self::Percent,
            "flag" => Self::Flag,
            "uid" => Self::Uid,
            "word" => Self::Word,
            other => return Err(ContractProblem::Malformed(format!("type {other}"))),
        })
    }
}

/// One value a kind may carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueRule {
    pub(super) path: ValuePath,
    pub(super) shape: ValueShape,
    pub(super) words: Vec<String>,
}

impl ValueRule {
    /// The name of the value.
    #[must_use]
    pub fn path(&self) -> &ValuePath {
        &self.path
    }

    /// What the value is.
    #[must_use]
    pub fn shape(&self) -> ValueShape {
        self.shape
    }

    /// The words a [`ValueShape::Word`] value may take (empty for every other shape).
    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.words
    }

    /// Whether the text `value` is allowed here: any text, except for a word value, which must be one of the listed words.
    #[must_use]
    pub fn allows(&self, value: &str) -> bool {
        self.shape != ValueShape::Word || self.words.iter().any(|w| w == value)
    }
}

/// One kind of node the renderer emits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindRule {
    pub(super) name: KindName,
    pub(super) role: String,
    pub(super) about: String,
    pub(super) values: Vec<ValueRule>,
}

impl KindRule {
    /// The kind (`Node::kind`).
    #[must_use]
    pub fn name(&self) -> &KindName {
        &self.name
    }

    /// How the node hangs on its parent (`root`, `row`, `bar`, `edge`), as the contract says.
    #[must_use]
    pub fn role(&self) -> &str {
        &self.role
    }

    /// One sentence on what the kind is (for readers of the data, not for users).
    #[must_use]
    pub fn about(&self) -> &str {
        &self.about
    }

    /// The values the kind may carry.
    #[must_use]
    pub fn values(&self) -> &[ValueRule] {
        &self.values
    }

    /// The rule of the value `path`, if the kind may carry it.
    #[must_use]
    pub fn value(&self, path: &ValuePath) -> Option<&ValueRule> {
        self.values.iter().find(|v| v.path == *path)
    }
}
