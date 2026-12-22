//! Pattern: Builder (one pass over the TOML tables, every word checked once) - reads a renderer contract file.

use super::{KindRule, NodeRole, RendererKey, ValueRule, ValueShape, ValueWord};
use crate::object::KindName;
use fs_kernel_types::CheckedName;
use toml::{Table, Value};

/// Why a contract file or a word of it is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContractProblem {
    /// The text is not TOML.
    NotToml(String),
    /// A required key is missing or has the wrong type (the key's name).
    Missing(String),
    /// A word is not well formed (kind name, value path or value type).
    Malformed(String),
    /// Two entries carry the same name (kind, or value path inside one kind).
    Twice(String),
    /// The word is not declared by the contract.
    Undeclared(String),
}

impl std::fmt::Display for ContractProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (what, word) = match self {
            Self::NotToml(w) => ("not TOML", w),
            Self::Missing(w) => ("missing or wrong type", w),
            Self::Malformed(w) => ("malformed", w),
            Self::Twice(w) => ("declared twice", w),
            Self::Undeclared(w) => ("not declared by the contract", w),
        };
        write!(f, "{what}: {word}")
    }
}

impl std::error::Error for ContractProblem {}

/// Pattern: Value Object - the name of a value of a node (`start`, `relation`): 1 to 64 bytes of ASCII lower-case letters, digits,
/// `-`, `_`, the first a letter. Checked once; no `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValuePath {
    path: String,
}

impl ValuePath {
    /// The path `text`.
    ///
    /// # Errors
    /// [`ContractProblem::Malformed`] for any other spelling.
    pub fn parse(text: &str) -> Result<Self, ContractProblem> {
        let ok = text.len() <= 64
            && text.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'));
        if ok {
            Ok(Self { path: text.into() })
        } else {
            Err(ContractProblem::Malformed(text.into()))
        }
    }

    /// The word as written on a `Value::path`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.path
    }
}

/// The vocabulary of one renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererContract {
    renderer: RendererKey,
    version: semver::Version,
    kinds: Vec<KindRule>,
}

fn text(t: &Table, key: &str) -> Result<String, ContractProblem> {
    t.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ContractProblem::Missing(key.into()))
}

fn list<'a>(t: &'a Table, key: &str) -> &'a [Value] {
    t.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn value_rule(v: &Value) -> Result<ValueRule, ContractProblem> {
    let t = v
        .as_table()
        .ok_or_else(|| ContractProblem::Missing("kind.value".into()))?;
    let shape = ValueShape::parse(&text(t, "type")?)?;
    let words = list(t, "words")
        .iter()
        .map(|w| {
            w.as_str()
                .map(ValueWord::new)
                .ok_or_else(|| ContractProblem::Malformed("a listed word is not text".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if (shape == ValueShape::Word) == words.is_empty() {
        return Err(ContractProblem::Malformed(
            "words belong to word values only".into(),
        ));
    }
    Ok(ValueRule {
        path: ValuePath::parse(&text(t, "path")?)?,
        shape,
        words,
    })
}

fn kind_rule(v: &Value) -> Result<KindRule, ContractProblem> {
    let t = v
        .as_table()
        .ok_or_else(|| ContractProblem::Missing("kind".into()))?;
    let name = text(t, "name")?;
    let name = KindName::parse(&name).map_err(|_| ContractProblem::Malformed(name))?;
    let values = list(t, "value")
        .iter()
        .map(value_rule)
        .collect::<Result<Vec<_>, _>>()?;
    for (n, v) in values.iter().enumerate() {
        if values[..n].iter().any(|o| o.path == v.path) {
            return Err(ContractProblem::Twice(format!(
                "{name}.{}",
                v.path.as_str()
            )));
        }
    }
    Ok(KindRule {
        name,
        role: NodeRole::parse(&text(t, "role")?)?,
        values,
    })
}

impl RendererContract {
    /// Reads a contract file (the form of `data/renderers/gantt.toml`).
    ///
    /// # Errors
    /// [`ContractProblem`] for text that is not TOML, a missing key, a malformed word or a name used twice.
    pub fn parse(source: &str) -> Result<Self, ContractProblem> {
        let table: Table = source
            .parse()
            .map_err(|e: toml::de::Error| ContractProblem::NotToml(e.to_string()))?;
        let kinds = list(&table, "kind")
            .iter()
            .map(kind_rule)
            .collect::<Result<Vec<_>, _>>()?;
        for (n, k) in kinds.iter().enumerate() {
            if kinds[..n].iter().any(|o| o.name == k.name) {
                return Err(ContractProblem::Twice(k.name.to_string()));
            }
        }
        Ok(Self {
            renderer: RendererKey::parse(&text(&table, "renderer")?)?,
            version: {
                let v = text(&table, "version")?;
                semver::Version::parse(&v).map_err(|_| ContractProblem::Malformed(v))?
            },
            kinds,
        })
    }

    /// The key of the renderer this vocabulary belongs to (`Keyed::key`).
    #[must_use]
    pub fn renderer(&self) -> &RendererKey {
        &self.renderer
    }

    /// The version of the vocabulary (only appended to).
    #[must_use]
    pub fn version(&self) -> &semver::Version {
        &self.version
    }

    /// Every kind, in the order of the file.
    #[must_use]
    pub fn kinds(&self) -> &[KindRule] {
        &self.kinds
    }

    /// The rule of the kind `name`, if the renderer may emit it.
    #[must_use]
    pub fn kind(&self, name: &KindName) -> Option<&KindRule> {
        self.kinds.iter().find(|k| k.name == *name)
    }
}
