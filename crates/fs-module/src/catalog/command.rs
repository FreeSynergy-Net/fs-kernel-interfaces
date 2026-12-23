//! One command in a catalog (`commands[]`).
//!
//! Pattern: Value Object (parse once at the edge). The two wire booleans `human_only` and `seat_only` are ONE [`CallerLimit`] here: both
//! set is a refusal, so the contradiction cannot be represented. `call` is text and is never interpreted.

use super::grants::{CatalogGrant, read_grants};
use super::help::HelpRef;
use super::param::CatalogParam;
use super::parse::{Obj, put, put_if, put_list, put_text};
use super::problem::CatalogProblem;
use super::words::{ActivityWord, CallText, ParamPath, TextName};
use crate::declared::Access;
use crate::expect::Expect;
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindName};
use fs_kernel_types::CommandWord;
use serde_json::{Map, Value};

/// Who may send a command, narrower than the door says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CallerLimit {
    /// Only a person (`human_only`).
    HumanOnly,
    /// Only the seat of a module (`seat_only`).
    SeatOnly,
}

/// The ceiling of the bytes served WITH a command (`blob`): both numbers are whole and above zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogBlob {
    /// The most bytes.
    pub max_bytes: u64,
    /// The deadline in whole seconds.
    pub deadline_secs: u64,
}

/// One declared command.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogCommand {
    /// The contract key (`card.move`).
    pub capability: CommandKey,
    /// The kind the command is for (`Person`).
    pub object: KindName,
    /// The AS2 activity.
    pub activity: ActivityWord,
    /// What it does to the data.
    pub access: Option<Access>,
    /// Who may send it, narrower than the door.
    pub limit: Option<CallerLimit>,
    /// The function word of the set `records.read` this command IS.
    pub reads: Option<CommandWord>,
    /// Never interpreted, never run.
    pub call: Option<CallText>,
    /// The NAME of the title text.
    pub label: Option<TextName>,
    /// The NAME of the confirm question.
    pub question: Option<TextName>,
    /// The command that takes this one back.
    pub revert: Option<CommandKey>,
    /// Alternatives: from each inner list at least one name must be given.
    pub one_of: Vec<Vec<ParamPath>>,
    /// The NAME of the help text.
    pub help: Option<HelpRef>,
    /// The parameters.
    pub params: Vec<CatalogParam>,
    /// An imported file may ask for it.
    pub import: bool,
    /// Whether the caller must send the revision it saw.
    pub expect: Expect,
    /// The ceiling of the bytes served with it.
    pub blob: Option<CatalogBlob>,
    /// What a filled person field of the record opens: empty = sight only (the default).
    pub grants: Vec<CatalogGrant>,
}

impl CatalogCommand {
    /// A command with the three required words and nothing else said.
    #[must_use]
    pub fn new(capability: CommandKey, object: KindName, activity: ActivityWord) -> Self {
        Self {
            capability,
            object,
            activity,
            access: None,
            limit: None,
            reads: None,
            call: None,
            label: None,
            question: None,
            revert: None,
            one_of: Vec::new(),
            help: None,
            params: Vec::new(),
            import: false,
            expect: Expect::None,
            blob: None,
            grants: Vec::new(),
        }
    }

    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let mut c = Self::new(
            o.need_word("capability", |t| CommandKey::parse(t).ok())?,
            o.need_word("object", |t| KindName::parse(t).ok())?,
            o.need_word("activity", |t| ActivityWord::parse(t).ok())?,
        );
        let human = o.flag("human_only")?;
        let seat = o.flag("seat_only")?;
        c.limit = match (human, seat) {
            (true, true) => return Err(CatalogProblem::new("catalog-both-limits", path)),
            (true, false) => Some(CallerLimit::HumanOnly),
            (false, true) => Some(CallerLimit::SeatOnly),
            (false, false) => None,
        };
        c.reads = o.word("reads", |t| CommandWord::parse(t).ok())?;
        c.access = o.word("access", |t| (!t.is_empty()).then(|| Access::from_word(t)))?;
        c.call = o.text("call")?.map(CallText::new);
        c.label = o.word("label", |t| TextName::parse(t).ok())?;
        c.question = o.word("question", |t| TextName::parse(t).ok())?;
        c.revert = o.word("revert", |t| CommandKey::parse(t).ok())?;
        c.one_of = read_one_of(&mut o)?;
        if let Some(help) = o.take("help") {
            c.help = Some(HelpRef::read(help, &o.at("help"))?);
        }
        c.params = o.rows("params", CatalogParam::read)?;
        c.import = o.flag("import")?;
        c.expect = o
            .word("expect", |t| {
                matches!(t, "none" | "required").then(|| Expect::from_word(t))
            })?
            .unwrap_or_default();
        c.blob = read_blob(&mut o)?;
        c.grants = read_grants(&mut o)?;
        o.finish()?;
        Ok(c)
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "capability", self.capability.as_str());
        put(&mut m, "object", self.object.as_str());
        put(&mut m, "activity", self.activity.as_str());
        put_text(&mut m, "access", self.access.as_ref().map(access_word));
        put_if(
            &mut m,
            "human_only",
            self.limit == Some(CallerLimit::HumanOnly),
        );
        put_if(
            &mut m,
            "seat_only",
            self.limit == Some(CallerLimit::SeatOnly),
        );
        put_text(
            &mut m,
            "reads",
            self.reads.as_ref().map(CheckedName::as_str),
        );
        put_text(&mut m, "call", self.call.as_ref().map(CallText::as_str));
        put_text(&mut m, "label", self.label.as_ref().map(TextName::as_str));
        put_text(
            &mut m,
            "question",
            self.question.as_ref().map(TextName::as_str),
        );
        put_text(
            &mut m,
            "revert",
            self.revert.as_ref().map(CheckedName::as_str),
        );
        let groups = self
            .one_of
            .iter()
            .map(|g| Value::from(g.iter().map(ParamPath::as_str).collect::<Vec<_>>()))
            .collect();
        put_list(&mut m, "one_of", groups);
        if let Some(help) = &self.help {
            put(&mut m, "help", help.to_value());
        }
        put_list(
            &mut m,
            "params",
            self.params.iter().map(CatalogParam::to_value).collect(),
        );
        put_if(&mut m, "import", self.import);
        if self.expect != Expect::None {
            put(&mut m, "expect", "required");
        }
        if let Some(b) = self.blob {
            put(
                &mut m,
                "blob",
                serde_json::json!({ "max_bytes": b.max_bytes, "deadline": b.deadline_secs }),
            );
        }
        put_list(
            &mut m,
            "grants",
            self.grants.iter().map(CatalogGrant::to_value).collect(),
        );
        Value::Object(m)
    }
}

fn access_word(access: &Access) -> &str {
    match access {
        Access::Read => "read",
        Access::Write => "write",
        Access::Delete => "delete",
        Access::Other(word) => word,
    }
}

/// `one_of`: a list of non-empty lists of parameter paths.
fn read_one_of(o: &mut Obj<'_>) -> Result<Vec<Vec<ParamPath>>, CatalogProblem> {
    let groups = o.list("one_of")?;
    groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let bad =
                || CatalogProblem::new("catalog-bad-value", format!("{}[{i}]", o.at("one_of")));
            let names = g.as_array().filter(|a| !a.is_empty()).ok_or_else(bad)?;
            names
                .iter()
                .map(|n| {
                    n.as_str()
                        .and_then(|t| ParamPath::parse(t).ok())
                        .ok_or_else(bad)
                })
                .collect()
        })
        .collect()
}

/// `blob`: `{ "max_bytes", "deadline" }`, whole numbers above zero.
fn read_blob(o: &mut Obj<'_>) -> Result<Option<CatalogBlob>, CatalogProblem> {
    let Some(value) = o.take("blob") else {
        return Ok(None);
    };
    let path = o.at("blob");
    let mut b = Obj::of(value, &path)?;
    let mut whole = |key: &'static str| match b.need(key)?.as_u64() {
        Some(n) if n > 0 => Ok(n),
        _ => Err(CatalogProblem::new(
            "catalog-bad-value",
            format!("{path}.{key}"),
        )),
    };
    let blob = CatalogBlob {
        max_bytes: whole("max_bytes")?,
        deadline_secs: whole("deadline")?,
    };
    b.finish()?;
    Ok(Some(blob))
}
