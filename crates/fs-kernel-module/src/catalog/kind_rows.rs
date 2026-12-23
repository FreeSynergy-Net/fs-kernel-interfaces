//! The small rows of a kind in a catalog: a joined set, a function declared away, a record rule, the facts of a word, a form reference, the AI access.
//!
//! Pattern: Value Object (parse once at the edge; each row is one declared fact).

use super::parse::{Obj, put, put_if, put_text};
use super::problem::CatalogProblem;
use super::words::{SetName, TextName};
use crate::expect::Expect;
use crate::sheet::OldKey;
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::module::{FormWord, Value as Pair};
use fs_kernel_interfaces::object::{CheckedName, CommandKey, ConditionSpec};
use fs_kernel_types::CommandWord;
use serde_json::{Map, Value};

/// A set a kind joined, at the version the module was written for (`{ "set", "version" }`, a whole version from 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSet {
    /// The name of the set.
    pub name: SetName,
    /// Its version, from 1.
    pub version: u32,
}

/// A function declared away with the NAME of the text that says why (`{ "function", "reason" }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogAbsent {
    /// The function word.
    pub function: CommandWord,
    /// The NAME of the reason text.
    pub reason: TextName,
}

/// A record rule of one word: refuse unless `spec` holds, and say why with the text `says`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogRule {
    /// The function word the rule guards.
    pub word: CommandWord,
    /// The NAME of the text that says why the word was refused.
    pub says: TextName,
    /// The flat `path: text` pairs of the condition, as written (an edge form: checked into `condition` when read).
    pub spec: Vec<(String, String)>,
    /// The condition the pairs say, checked once.
    pub condition: ConditionSpec,
}

/// The tighten-only facts of one generated word of a kind (`{ "word", "human_only", "expect", "ask" }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogWordFact {
    /// The function word.
    pub word: CommandWord,
    /// Only a person may send it.
    pub human_only: bool,
    /// `required` raises the word; `none` says nothing.
    pub expect: Expect,
    /// The NAME of the text of the confirm question.
    pub ask: Option<TextName>,
}

/// What an AI actor may do with the objects of a kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AiAccess {
    /// Sees none, writes none (a kind that does not say reads this: fail closed).
    #[default]
    No,
    /// May read.
    Read,
    /// May read and write.
    Write,
}

impl AiAccess {
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        match word {
            "no" => Some(Self::No),
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            _ => None,
        }
    }

    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Read => "read",
            Self::Write => "write",
        }
    }
}

/// A form a kind delivers: `name@x.y.z`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormRef {
    /// The form name.
    pub name: FormWord,
    /// The form version, plain `x.y.z`, no leading zero.
    pub version: Version,
}

impl FormRef {
    /// Reads `name@x.y.z` once.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (name, version) = text.split_once('@')?;
        let plain = version.split('.').count() == 3
            && version.split('.').all(|n| {
                n == "0" || (!n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()))
            });
        plain.then_some(())?;
        Some(Self {
            name: FormWord::parse(name).ok()?,
            version: Version::parse(version)?,
        })
    }
}

impl std::fmt::Display for FormRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}

pub(crate) fn read_set(value: &Value, path: &str) -> Result<CatalogSet, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let name = o.need_word("set", |t| SetName::parse(t).ok())?;
    let version = o
        .need("version")?
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| *v > 0)
        .ok_or_else(|| o.bad("version"))?;
    o.finish()?;
    Ok(CatalogSet { name, version })
}

pub(crate) fn read_absent(value: &Value, path: &str) -> Result<CatalogAbsent, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let absent = CatalogAbsent {
        function: o.need_word("function", |t| CommandWord::parse(t).ok())?,
        reason: o.need_word("reason", |t| TextName::parse(t).ok())?,
    };
    o.finish()?;
    Ok(absent)
}

pub(crate) fn read_rule(value: &Value, path: &str) -> Result<CatalogRule, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let word = o.need_word("word", |t| CommandWord::parse(t).ok())?;
    let says = o.need_word("says", |t| TextName::parse(t).ok())?;
    let Value::Object(pairs) = o.need("spec")? else {
        return Err(o.wrong("spec"));
    };
    let spec = pairs
        .iter()
        .map(|(k, v)| {
            v.as_str()
                .map(|t| (k.clone(), t.to_owned()))
                .ok_or_else(|| o.bad("spec"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let args: Vec<Pair> = spec.iter().map(|(k, t)| Pair::new(k, t)).collect();
    let condition = ConditionSpec::from_args("", &args)
        .ok()
        .flatten()
        .ok_or_else(|| o.bad("spec"))?;
    o.finish()?;
    Ok(CatalogRule {
        word,
        says,
        spec,
        condition,
    })
}

pub(crate) fn read_fact(value: &Value, path: &str) -> Result<CatalogWordFact, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let fact = CatalogWordFact {
        word: o.need_word("word", |t| CommandWord::parse(t).ok())?,
        human_only: o.flag("human_only")?,
        expect: o
            .word("expect", |t| {
                matches!(t, "none" | "required").then(|| Expect::from_word(t))
            })?
            .unwrap_or_default(),
        ask: o.word("ask", |t| TextName::parse(t).ok())?,
    };
    o.finish()?;
    Ok(fact)
}

pub(crate) fn read_old_key(value: &Value, path: &str) -> Result<OldKey, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let old = OldKey {
        word: o.need_word("word", |t| CommandWord::parse(t).ok())?,
        key: o.need_word("key", |t| CommandKey::parse(t).ok())?,
    };
    o.finish()?;
    Ok(old)
}

pub(crate) fn set_value(s: &CatalogSet) -> Value {
    serde_json::json!({ "set": s.name.as_str(), "version": s.version })
}

pub(crate) fn absent_value(a: &CatalogAbsent) -> Value {
    serde_json::json!({ "function": a.function.as_str(), "reason": a.reason.as_str() })
}

pub(crate) fn rule_value(r: &CatalogRule) -> Value {
    let spec: Map<String, Value> = r
        .spec
        .iter()
        .map(|(k, t)| (k.clone(), Value::from(t.as_str())))
        .collect();
    serde_json::json!({ "word": r.word.as_str(), "says": r.says.as_str(), "spec": spec })
}

pub(crate) fn fact_value(f: &CatalogWordFact) -> Value {
    let mut m = Map::new();
    put(&mut m, "word", f.word.as_str());
    put_if(&mut m, "human_only", f.human_only);
    if f.expect != Expect::None {
        put(&mut m, "expect", "required");
    }
    put_text(&mut m, "ask", f.ask.as_ref().map(TextName::as_str));
    Value::Object(m)
}

pub(crate) fn old_key_value(k: &OldKey) -> Value {
    serde_json::json!({ "word": k.word.as_str(), "key": k.key.as_str() })
}
