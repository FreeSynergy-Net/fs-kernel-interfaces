//! Pattern: Value Object (parse, don't validate) over Registry data - the typed names of the `gantt` vocabulary.
//!
//! The words come from `data/renderers/gantt.toml`; nothing here lists a kind or a path. A value of these types is a word the
//! contract declares, so a producer (planning) and a reader (the timeline component) cannot disagree about spelling.

use super::{ContractProblem, KindRule, NodeRole, RendererContract, ValuePath, ValueRule};
use crate::object::KindName;
use fs_kernel_types::CheckedName;
use std::sync::OnceLock;

/// The contract file as written in `data/renderers/gantt.toml`, for programs that read it themselves.
pub const GANTT_SOURCE: &str = include_str!("../../../data/renderers/gantt.toml");

/// The role of the kind that ties two tasks, and the value of it that names the tie: the one shape of the file the typed
/// [`GanttRelation`] relies on (the words themselves stay data).
const EDGE_ROLE: &str = "edge";
const RELATION_PATH: &str = "relation";

/// The `gantt` vocabulary, read once from [`GANTT_SOURCE`].
///
/// # Panics
/// Never: the file is checked by the tests of this crate, and a refused file cannot be released.
#[must_use]
pub fn gantt() -> &'static RendererContract {
    static CONTRACT: OnceLock<RendererContract> = OnceLock::new();
    CONTRACT.get_or_init(|| {
        RendererContract::parse(GANTT_SOURCE)
            .expect("data/renderers/gantt.toml is a valid contract")
    })
}

/// Pattern: Value Object - a kind of node of the Gantt vocabulary (`gantt.row`, `gantt.bar` ...), declared by the contract.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GanttKind {
    name: KindName,
}

impl GanttKind {
    /// The kind `text` (a `Node::kind`).
    ///
    /// # Errors
    /// [`ContractProblem::Undeclared`] when the contract does not declare it.
    pub fn parse(text: &str) -> Result<Self, ContractProblem> {
        let undeclared = || ContractProblem::Undeclared(text.into());
        let name = KindName::parse(text).map_err(|_| undeclared())?;
        gantt()
            .kind(&name)
            .map(|_| Self { name })
            .ok_or_else(undeclared)
    }

    /// Every kind the contract declares, in the order of the file.
    #[must_use]
    pub fn all() -> Vec<Self> {
        gantt()
            .kinds()
            .iter()
            .map(|k| Self {
                name: k.name().clone(),
            })
            .collect()
    }

    /// The kind as a [`KindName`].
    #[must_use]
    pub fn name(&self) -> &KindName {
        &self.name
    }

    /// The word as written on `Node::kind`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        use fs_kernel_types::CheckedName as _;
        self.name.as_str()
    }

    /// What the contract says about this kind.
    ///
    /// # Panics
    /// Never: a `GanttKind` is only made from a declared name.
    #[must_use]
    pub fn rule(&self) -> &'static KindRule {
        gantt()
            .kind(&self.name)
            .expect("a GanttKind names a declared kind")
    }
}

impl std::fmt::Display for GanttKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Pattern: Value Object - a value path that one kind of the Gantt vocabulary declares (`start` of `gantt.bar`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GanttPath {
    kind: GanttKind,
    path: ValuePath,
}

impl GanttPath {
    /// The value `text` of `kind`.
    ///
    /// # Errors
    /// [`ContractProblem::Undeclared`] when `kind` does not declare it.
    pub fn of(kind: &GanttKind, text: &str) -> Result<Self, ContractProblem> {
        let undeclared = || ContractProblem::Undeclared(format!("{kind}.{text}"));
        let path = ValuePath::parse(text).map_err(|_| undeclared())?;
        kind.rule().value(&path).ok_or_else(undeclared)?;
        Ok(Self {
            kind: kind.clone(),
            path,
        })
    }

    /// Every value the kind declares.
    #[must_use]
    pub fn all_of(kind: &GanttKind) -> Vec<Self> {
        kind.rule()
            .values()
            .iter()
            .map(|v| Self {
                kind: kind.clone(),
                path: v.path().clone(),
            })
            .collect()
    }

    /// The kind that carries the value.
    #[must_use]
    pub fn kind(&self) -> &GanttKind {
        &self.kind
    }

    /// The word as written on `Value::path`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.path.as_str()
    }

    /// What the contract says about this value.
    ///
    /// # Panics
    /// Never: a `GanttPath` is only made from a declared value.
    #[must_use]
    pub fn rule(&self) -> &'static ValueRule {
        self.kind
            .rule()
            .value(&self.path)
            .expect("a GanttPath names a declared value")
    }
}

impl std::fmt::Display for GanttPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.kind, self.path.as_str())
    }
}

/// Pattern: Value Object - how two tasks are tied: one of the RFC 9253 `RELTYPE` words the contract lists
/// (`FINISHTOSTART`, `FINISHTOFINISH`, `STARTTOSTART`, `STARTTOFINISH`), never an own abbreviation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GanttRelation {
    word: String,
}

impl GanttRelation {
    fn rule() -> Option<&'static ValueRule> {
        let path = ValuePath::parse(RELATION_PATH).ok()?;
        gantt()
            .kinds()
            .iter()
            .filter(|k| NodeRole::parse(EDGE_ROLE).is_ok_and(|r| *k.role() == r))
            .find_map(|k| k.value(&path))
    }

    /// The relation `word`.
    ///
    /// # Errors
    /// [`ContractProblem::Undeclared`] for any word the contract does not list (case counts).
    pub fn parse(word: &str) -> Result<Self, ContractProblem> {
        match Self::rule() {
            Some(rule) if rule.words().iter().any(|w| w.as_str() == word) => {
                Ok(Self { word: word.into() })
            }
            _ => Err(ContractProblem::Undeclared(word.into())),
        }
    }

    /// Every relation the contract lists.
    #[must_use]
    pub fn all() -> Vec<Self> {
        Self::rule().map_or_else(Vec::new, |r| {
            r.words()
                .iter()
                .map(|w| Self {
                    word: w.to_string(),
                })
                .collect()
        })
    }

    /// The word as written on the `relation` value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.word
    }
}

impl std::fmt::Display for GanttRelation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.word)
    }
}
