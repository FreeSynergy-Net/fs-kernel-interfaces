//! The stamps of a kind (`stamped`) and its append-only mark (`append_only`): which field the HOST fills, and from what.
//!
//! Pattern: Value Object (parse once at the edge) + Specification (the field checks). A stamp source is a closed set; there is no
//! default stamp, a field is stamped only when the catalog says so. A child kind inherits the stamps and the append-only mark of its
//! parents in the same document: its own stamp of the same field overrides only within the same source word (a sequence may change its `within`; a change of the word is refused, so `initiator` never becomes `now`), and it cannot switch a parent's `append_only` off.

use super::kind::CatalogKind;
use super::parse::Obj;
use super::problem::CatalogProblem;
use super::words::ScopeWord;
use fs_kernel_types::{CheckedName, PartName};
use serde_json::{Map, Value};

/// The scope a sequence counts within: a field name of the kind (`project`) or a scope word (`own-contract`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampScope(String);

impl StampScope {
    /// `Some` when `text` is a field name or a scope word.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (PartName::parse(text).is_ok() || ScopeWord::parse(text).is_ok())
            .then(|| Self(text.to_owned()))
    }

    /// The scope as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where the host takes the value of a stamped field from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StampSource {
    /// The time of the write (`"now"`).
    Now,
    /// The actor who started the write (`"initiator"`).
    Initiator,
    /// The next number within a scope (`{ "sequence": { "within": ... } }`).
    Sequence {
        /// The field or scope the numbers count within.
        within: StampScope,
    },
}

impl StampSource {
    /// The word of the source: `now`, `initiator` or `sequence`.
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::Initiator => "initiator",
            Self::Sequence { .. } => "sequence",
        }
    }

    /// The `within` text of a sequence; `None` for the other sources.
    #[must_use]
    pub fn within(&self) -> Option<&str> {
        match self {
            Self::Sequence { within } => Some(within.as_str()),
            _ => None,
        }
    }

    fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        match value {
            Value::String(word) => match word.as_str() {
                "now" => Ok(Self::Now),
                "initiator" => Ok(Self::Initiator),
                _ => Err(CatalogProblem::new("catalog-bad-value", path)),
            },
            Value::Object(_) => {
                let mut o = Obj::of(value, path)?;
                let inner = o.need("sequence")?;
                o.finish()?;
                let mut s = Obj::of(inner, &format!("{path}.sequence"))?;
                let within = s.need_word("within", StampScope::parse)?;
                s.finish()?;
                Ok(Self::Sequence { within })
            }
            _ => Err(CatalogProblem::new("catalog-wrong-type", path)),
        }
    }

    fn to_value(&self) -> Value {
        match self {
            Self::Now | Self::Initiator => Value::from(self.word()),
            Self::Sequence { within } => {
                serde_json::json!({ "sequence": { "within": within.as_str() } })
            }
        }
    }
}

/// Reads `stamped`: `{ field: source }`, sorted by field name.
pub(crate) fn read_stamped(
    o: &mut Obj<'_>,
) -> Result<Vec<(PartName, StampSource)>, CatalogProblem> {
    let path = o.at("stamped");
    let Some(value) = o.take("stamped") else {
        return Ok(Vec::new());
    };
    let Value::Object(map) = value else {
        return Err(CatalogProblem::new("catalog-wrong-type", path));
    };
    let mut out = Vec::new();
    for (name, source) in map {
        let at = format!("{path}.{name}");
        let field = PartName::parse(name)
            .map_err(|_| CatalogProblem::new("catalog-bad-value", at.clone()))?;
        out.push((field, StampSource::read(source, &at)?));
    }
    out.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    Ok(out)
}

/// `stamped` as JSON (`None` when the kind stamps nothing).
pub(crate) fn stamped_value(stamped: &[(PartName, StampSource)]) -> Option<Value> {
    (!stamped.is_empty()).then(|| {
        let map: Map<String, Value> = stamped
            .iter()
            .map(|(f, s)| (f.as_str().to_owned(), s.to_value()))
            .collect();
        Value::Object(map)
    })
}

/// Every stamped field must be a field of the kind (own or inherited from a parent of the same document); the host itself refuses a
/// caller value for a stamped field, so `read_only` is not required. A field of a published base kind is not seen here: a stamp on it is refused as unknown.
///
/// # Errors
/// `catalog-stamp-unknown-field` (path `<kind path>.stamped.<field>`): the kind has no such field.
fn check_stamped(kinds: &[CatalogKind], index: usize, path: &str) -> Result<(), CatalogProblem> {
    for (name, _) in &kinds[index].stamped {
        let at = format!("{path}.stamped.{}", name.as_str());
        if !has_field(kinds, index, name, &mut Vec::new()) {
            return Err(CatalogProblem::new("catalog-stamp-unknown-field", at));
        }
    }
    Ok(())
}

/// Whether kind `index` or a parent of the same document has the field `name`.
fn has_field(
    kinds: &[CatalogKind],
    index: usize,
    name: &PartName,
    walked: &mut Vec<usize>,
) -> bool {
    if walked.contains(&index) {
        return false;
    }
    walked.push(index);
    kinds[index].fields.iter().any(|f| f.name == *name)
        || kinds[index]
            .extends
            .iter()
            .filter_map(|e| kinds.iter().position(|k| k.object.as_ref() == Some(e)))
            .any(|p| has_field(kinds, p, name, walked))
}

/// Gives every kind the stamps and the append-only mark of its parents in the same document (`extends` names the parent's `object`).
/// `raw` is the `kinds` list as written, to tell an explicit `append_only: false` from a missing key.
///
/// # Errors
/// `catalog-stamp-parents-disagree` (path `kinds[i].stamped.<field>`): two parents stamp one field differently and the child does not name its own stamp. `catalog-stamp-source-changed` (path `kinds[i].stamped.<field>`): a child gives an inherited stamp another source word. `catalog-append-only-cleared` (path `kinds[i].append_only`): a child says `false` where a parent is append-only. The stamp checks (field exists, the host writes it) run on the merged list.
pub(crate) fn inherit(kinds: &mut [CatalogKind], raw: &[Value]) -> Result<(), CatalogProblem> {
    let mut done = vec![false; kinds.len()];
    for i in 0..kinds.len() {
        resolve(kinds, raw, &mut done, &mut Vec::new(), i)?;
    }
    Ok(())
}

fn resolve(
    kinds: &mut [CatalogKind],
    raw: &[Value],
    done: &mut [bool],
    stack: &mut Vec<usize>,
    i: usize,
) -> Result<(), CatalogProblem> {
    if done[i] || stack.contains(&i) {
        return Ok(());
    }
    stack.push(i);
    let parents: Vec<usize> = kinds[i]
        .extends
        .iter()
        .filter_map(|e| kinds.iter().position(|k| k.object.as_ref() == Some(e)))
        .collect();
    let mut stamped: Vec<(PartName, StampSource)> = Vec::new();
    let mut append_only = false;
    // per field the source words the disagreeing parents use (the child may pick one of them, never a new one)
    let mut disagree: Vec<(PartName, Vec<&'static str>)> = Vec::new();
    for p in parents {
        resolve(kinds, raw, done, stack, p)?;
        append_only |= kinds[p].append_only;
        for (name, source) in &kinds[p].stamped {
            match stamped.iter().find(|(n, _)| n == name) {
                None => stamped.push((name.clone(), source.clone())),
                // two parents say different things about one field: the child must say it itself (checked below)
                Some((_, first)) if first != source => {
                    let first_word = first.word();
                    match disagree.iter_mut().find(|(n, _)| n == name) {
                        Some((_, words)) => {
                            if !words.contains(&source.word()) {
                                words.push(source.word());
                            }
                        }
                        None => disagree.push((name.clone(), vec![first_word, source.word()])),
                    }
                }
                Some(_) => {}
            }
        }
    }
    stack.pop();
    let path = format!("kinds[{i}]");
    let said_false = raw
        .get(i)
        .and_then(|k| k.get("append_only"))
        .is_some_and(|v| *v == Value::Bool(false));
    if append_only && said_false {
        return Err(CatalogProblem::new(
            "catalog-append-only-cleared",
            format!("{path}.append_only"),
        ));
    }
    let own = std::mem::take(&mut kinds[i].stamped);
    for (name, source) in own {
        // where two parents disagree the child picks the word of one of them; otherwise it may not change the inherited word
        let allowed = disagree.iter().position(|(n, _)| *n == name);
        let refused = match allowed {
            Some(at) => !disagree[at].1.contains(&source.word()),
            None => stamped
                .iter()
                .any(|(n, inherited)| *n == name && inherited.word() != source.word()),
        };
        if refused {
            return Err(CatalogProblem::new(
                "catalog-stamp-source-changed",
                format!("{path}.stamped.{}", name.as_str()),
            ));
        }
        if let Some(at) = allowed {
            disagree.remove(at);
        }
        stamped.retain(|(n, _)| *n != name);
        stamped.push((name, source));
    }
    if let Some((name, _)) = disagree.first() {
        return Err(CatalogProblem::new(
            "catalog-stamp-parents-disagree",
            format!("{path}.stamped.{}", name.as_str()),
        ));
    }
    stamped.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    kinds[i].stamped = stamped;
    kinds[i].append_only |= append_only;
    check_stamped(kinds, i, &path)?;
    done[i] = true;
    Ok(())
}
