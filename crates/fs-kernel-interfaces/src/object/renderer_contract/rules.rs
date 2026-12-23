//! Pattern: Value Object (the rules of one kind and of one value, as the data file states them).

use super::{ContractProblem, NodeRole, ValuePath, ValueWord, WordNotListed};
use crate::object::KindName;
use fs_kernel_decision::{Decide, Ruling};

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
    pub(super) words: Vec<ValueWord>,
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
    pub fn words(&self) -> &[ValueWord] {
        &self.words
    }
}

/// Pattern: Specification - the rule of one value as a decision: any text is fine, except for a word value, which must be one of
/// the listed words. Yes carries the word, no says why.
impl Decide<ValueWord> for ValueRule {
    type Yes = ValueWord;
    type No = WordNotListed;

    fn decide(&self, given: &ValueWord) -> Ruling<ValueWord, WordNotListed> {
        if self.shape != ValueShape::Word || self.words.contains(given) {
            Ruling::Yes(given.clone())
        } else {
            Ruling::No(WordNotListed)
        }
    }
}

/// One kind of node the renderer emits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindRule {
    pub(super) name: KindName,
    pub(super) role: NodeRole,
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
    pub fn role(&self) -> &NodeRole {
        &self.role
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
