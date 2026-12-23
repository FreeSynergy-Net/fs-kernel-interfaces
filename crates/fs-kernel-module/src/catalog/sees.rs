//! `sees` of a kind: who sees which record of it. A SECURITY key, so every word of it is typed and every unknown key is refused with its path.
//!
//! Pattern: Value Object (parse once at the edge; the shape of the blueprint's `sees` table: one source object or a list of them, OR-combined).

use super::parse::Obj;
use super::problem::CatalogProblem;
use super::words::ParamPath;
use serde_json::{Map, Value};

/// The source word of one `sees` object: exactly one per object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SeesKind {
    /// Only the owner (flag `true`).
    Owner,
    /// Through the field named.
    Via,
    /// Through the field named, one step further.
    Through,
    /// The group named by the field.
    Group,
    /// A stay: carries the stay keys.
    By,
    /// Shipped records (flag `true`).
    Shipped,
    /// Published records (flag `true`).
    Published,
}

const SOURCES: &[(&str, SeesKind)] = &[
    ("owner", SeesKind::Owner),
    ("via", SeesKind::Via),
    ("through", SeesKind::Through),
    ("group", SeesKind::Group),
    ("by", SeesKind::By),
    ("shipped", SeesKind::Shipped),
    ("published", SeesKind::Published),
];

/// The other keys a `by` source may carry: names of fields, checked by the host at its start.
const STAY: &[&str] = &["of", "on", "who", "at", "from", "until", "unless"];

impl SeesKind {
    fn word(self) -> &'static str {
        SOURCES.iter().find(|s| s.1 == self).map_or("", |s| s.0)
    }

    fn is_flag(self) -> bool {
        matches!(self, Self::Owner | Self::Shipped | Self::Published)
    }
}

/// One source object of `sees`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeesSource {
    /// The source word.
    pub kind: SeesKind,
    /// The field it names; `None` for the flag sources (`owner`, `shipped`, `published`).
    pub field: Option<ParamPath>,
    /// The stay keys of a `by` source (`of`, `on`, `who`, `at`, `from`, `until`, `unless`) with the field each names, in key order.
    pub stay: Vec<(String, ParamPath)>,
}

/// Who sees which record of a kind: one source object or a list of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeesDecl {
    /// The sources, at least one.
    pub sources: Vec<SeesSource>,
    /// Written as a list (also with one source) or as a single object.
    pub listed: bool,
}

fn read_source(value: &Value, path: &str) -> Result<SeesSource, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let mut found = None;
    for (word, kind) in SOURCES {
        if let Some(v) = o.take(word) {
            if found.is_some() {
                return Err(CatalogProblem::new("catalog-bad-value", path));
            }
            found = Some((*kind, v, *word));
        }
    }
    let (kind, v, word) = found.ok_or_else(|| CatalogProblem::new("catalog-missing-key", path))?;
    let field = if kind.is_flag() {
        (v.as_bool() == Some(true))
            .then_some(None)
            .ok_or_else(|| o.bad(word))?
    } else {
        let text = v.as_str().ok_or_else(|| o.wrong(word))?;
        Some(ParamPath::parse(text).map_err(|_| o.bad(word))?)
    };
    let mut stay = Vec::new();
    for key in STAY {
        if let Some(word) = o.word(key, |t| ParamPath::parse(t).ok())? {
            if kind != SeesKind::By {
                return Err(o.bad(key));
            }
            stay.push(((*key).to_owned(), word));
        }
    }
    o.finish()?;
    stay.sort();
    Ok(SeesSource { kind, field, stay })
}

impl SeesDecl {
    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        match value {
            Value::Array(list) if !list.is_empty() => Ok(Self {
                sources: list
                    .iter()
                    .enumerate()
                    .map(|(i, v)| read_source(v, &format!("{path}[{i}]")))
                    .collect::<Result<_, _>>()?,
                listed: true,
            }),
            Value::Array(_) => Err(CatalogProblem::new("catalog-bad-value", path)),
            other => Ok(Self {
                sources: vec![read_source(other, path)?],
                listed: false,
            }),
        }
    }

    pub(crate) fn to_value(&self) -> Value {
        let one = |s: &SeesSource| {
            let mut m = Map::new();
            m.insert(
                s.kind.word().to_owned(),
                s.field
                    .as_ref()
                    .map_or(Value::Bool(true), |f| Value::from(f.as_str())),
            );
            for (k, f) in &s.stay {
                m.insert(k.clone(), Value::from(f.as_str()));
            }
            Value::Object(m)
        };
        if self.listed {
            Value::Array(self.sources.iter().map(one).collect())
        } else {
            self.sources.first().map_or(Value::Null, one)
        }
    }
}
