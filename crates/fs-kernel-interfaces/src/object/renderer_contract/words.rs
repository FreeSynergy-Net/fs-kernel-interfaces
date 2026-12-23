//! Pattern: Value Object (parse, don't validate) - the small checked words of a renderer contract: the key of the renderer, the
//! role of a node, the text of a value. Each is checked once at the edge; nobody hands a bare `&str` around.

use super::ContractProblem;
use crate::object::Keyed;
use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};

fn word_ok(text: &str, dots: bool) -> bool {
    text.len() <= 64
        && text.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && text.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'-' | b'_')
                || (dots && b == b'.')
        })
}

/// Pattern: Value Object - the key of a renderer (`gantt`): the word its [`Keyed::key`] answers. 1 to 64 bytes of ASCII lower-case
/// letters, digits, `-`, `_`, `.`, the first a letter.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RendererKey {
    key: String,
}

impl RendererKey {
    /// The key `text`.
    ///
    /// # Errors
    /// [`ContractProblem::Malformed`] for any other spelling.
    pub fn parse(text: &str) -> Result<Self, ContractProblem> {
        if word_ok(text, true) {
            Ok(Self { key: text.into() })
        } else {
            Err(ContractProblem::Malformed(text.into()))
        }
    }

    /// Whether `renderer` carries this key (tell the key, do not fetch the text of the renderer).
    #[must_use]
    pub fn is_key_of(&self, renderer: &dyn Keyed) -> bool {
        renderer.key() == self.key
    }
}

impl std::fmt::Display for RendererKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.key)
    }
}

/// Pattern: Value Object - how a node hangs on its parent, as the contract names it (`root`, `row`, `bar`, `edge` for `gantt`).
/// The set belongs to each renderer's data and can grow, so it is a checked word, not an enum. Same spelling as a value path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeRole {
    role: String,
}

impl NodeRole {
    /// The role `text`.
    ///
    /// # Errors
    /// [`ContractProblem::Malformed`] for any other spelling.
    pub fn parse(text: &str) -> Result<Self, ContractProblem> {
        if word_ok(text, false) {
            Ok(Self { role: text.into() })
        } else {
            Err(ContractProblem::Malformed(text.into()))
        }
    }
}

impl std::fmt::Display for NodeRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.role)
    }
}

/// Pattern: Value Object - the text of one value of a node, as it comes over the wire (or a word the contract lists). Made at the
/// edge; a [`ValueRule`](super::ValueRule) judges it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ValueWord {
    text: String,
}

impl ValueWord {
    /// The value text `text`, as given.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self { text: text.into() }
    }

    /// The text, for the wire edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Display for ValueWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// The kind of problem of a word the contract does not list.
struct BadArguments;

impl Keyed for BadArguments {
    fn key(&self) -> &'static str {
        "bad-arguments"
    }
}

impl ProblemKind for BadArguments {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(400);
        STATUS
    }
}

/// Pattern: Strategy - why a [`ValueRule`](super::ValueRule) says no: the value is a word that the contract does not list. Code
/// `word-not-listed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct WordNotListed;

impl Why for WordNotListed {
    fn kind(&self) -> &'static dyn ProblemKind {
        &BadArguments
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("word-not-listed")
    }
}
