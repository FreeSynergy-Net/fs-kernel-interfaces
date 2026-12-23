//! `projections` of a catalog: the named shapes a native word may read.
//!
//! Pattern: Value Object (parse once at the edge; the shape of the blueprint's `projections` table: per name `words` and `kinds`, each kind with the fields it shows). Every key is checked, an unknown one is refused with its path.

use super::parse::{Obj, put, put_list};
use super::problem::CatalogProblem;
use super::words::ScopeWord;
use fs_kernel_interfaces::object::{CheckedName, KindKey};
use fs_kernel_types::{CommandWord, PartName};
use serde_json::{Map, Value};

/// One kind of a projection and the fields it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionKind {
    /// The kind.
    pub kind: KindKey,
    /// The fields shown.
    pub fields: Vec<PartName>,
}

/// One named projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// The native words that read it.
    pub words: Vec<CommandWord>,
    /// The kinds it shows, at least one.
    pub kinds: Vec<ProjectionKind>,
}

/// The named projections of a module, in name order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projections(pub Vec<(ScopeWord, Projection)>);

fn read_kind(value: &Value, path: &str) -> Result<ProjectionKind, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let kind = o.need_word("kind", |t| KindKey::parse(t).ok())?;
    let fields = o.words("fields", |t| PartName::parse(t).ok())?;
    o.finish()?;
    Ok(ProjectionKind { kind, fields })
}

fn read_projection(value: &Value, path: &str) -> Result<Projection, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let words = o.words("words", |t| CommandWord::parse(t).ok())?;
    o.need("words")?;
    let kinds = o.rows("kinds", read_kind)?;
    if kinds.is_empty() {
        return Err(o.bad("kinds"));
    }
    o.finish()?;
    Ok(Projection { words, kinds })
}

impl Projections {
    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let Value::Object(map) = value else {
            return Err(CatalogProblem::new("catalog-wrong-type", path));
        };
        map.iter()
            .map(|(name, v)| {
                let at = format!("{path}.{name}");
                let name = ScopeWord::parse(name)
                    .map_err(|_| CatalogProblem::new("catalog-bad-value", &at))?;
                Ok((name, read_projection(v, &at)?))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// The projections as the JSON the host reads.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut all = Map::new();
        for (name, p) in &self.0 {
            let mut m = Map::new();
            put(
                &mut m,
                "words",
                p.words
                    .iter()
                    .map(|w| Value::from(w.as_str()))
                    .collect::<Vec<_>>(),
            );
            let kinds = p
                .kinds
                .iter()
                .map(|k| {
                    let mut e = Map::new();
                    put(&mut e, "kind", k.kind.as_str());
                    put_list(
                        &mut e,
                        "fields",
                        k.fields.iter().map(|f| Value::from(f.as_str())).collect(),
                    );
                    Value::Object(e)
                })
                .collect();
            put(&mut m, "kinds", Value::Array(kinds));
            all.insert(name.as_str().to_owned(), Value::Object(m));
        }
        Value::Object(all)
    }
}
