//! Reads the commands of a `catalog/commands.json` into [`DeclaredCommand`]s: the key, the optional title `label`, and the
//! parameters with their art (`"type"`) and the optional dialog fields `min`, `max`, `choices`, `group`, `label` (the field's name), `hint`, `default`, `repeats`, `order`, and per command `question` (the word of the confirm question), `access`, `revert`, `one_of`, and what the wrapper asks: `object`, `activity`, `human_only`, `reads`; per parameter also `sees` and `field`.
//!
//! Pattern: Tolerant Reader – only the fields named here are read; every other field (`help`, `call`, ...) is ignored, a
//! missing `label`, `type`, `min`, `max`, `group`, parameter `label`, `hint`, `order`, `question`, `access` or `revert` is `None`, missing `choices`, `default` or `one_of` is empty, missing `repeats` is `false` (`human_only` alone closes on an unclear word), an unknown art is
//! [`ParamKind::Other`]. A field of the wrong type (`min` as text, `choices` not a list) is read as missing, like `label` and `type`; a
//! `choices` entry without text `value` and `label` is skipped. An old `commands.json` stays valid.

use crate::declared::{Access, Choice, CommandKind, DeclaredCommand, Param, ParamKind};
use crate::param_source::ParamSource;
use serde_json::Value;

/// Why a `commands.json` could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandsJsonError {
    /// The text is no JSON.
    Json(String),
    /// A part the reader needs is missing or has the wrong shape (e.g. a command without `capability`).
    Shape(String),
}

impl std::fmt::Display for CommandsJsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(e) => write!(f, "commands.json is no JSON: {e}"),
            Self::Shape(e) => write!(f, "commands.json has the wrong shape: {e}"),
        }
    }
}

impl std::error::Error for CommandsJsonError {}

/// Reads the `commands` of `text`. `commands.json` does not say on what a command works, so `kind_of(key)` does.
///
/// # Errors
/// [`CommandsJsonError`] when the text is no JSON, or a command has no `capability` or a parameter no `path`.
pub fn read_commands(
    text: &str,
    kind_of: impl Fn(&str) -> CommandKind,
) -> Result<Vec<DeclaredCommand>, CommandsJsonError> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| CommandsJsonError::Json(e.to_string()))?;
    let list = root
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| CommandsJsonError::Shape("no `commands` list".into()))?;
    list.iter()
        .map(|c| {
            let key = c
                .get("capability")
                .and_then(Value::as_str)
                .ok_or_else(|| CommandsJsonError::Shape("a command without `capability`".into()))?;
            let params = match c.get("params").and_then(Value::as_array) {
                Some(ps) => ps
                    .iter()
                    .map(|p| read_param(key, p))
                    .collect::<Result<_, _>>()?,
                None => Vec::new(),
            };
            Ok(DeclaredCommand {
                key: key.to_owned(),
                label: c.get("label").and_then(Value::as_str).map(str::to_owned),
                kind: kind_of(key),
                params,
                access: c
                    .get("access")
                    .and_then(Value::as_str)
                    .map(Access::from_word),
                question: text_of(c, "question"),
                revert: text_of(c, "revert"),
                one_of: read_one_of(c),
                object: text_of(c, "object"),
                activity: text_of(c, "activity"),
                human_only: read_human_only(c),
                reads: text_of(c, "reads"),
            })
        })
        .collect()
}

fn read_param(command: &str, p: &Value) -> Result<Param, CommandsJsonError> {
    let name = p.get("path").and_then(Value::as_str).ok_or_else(|| {
        CommandsJsonError::Shape(format!("{command}: a parameter without `path`"))
    })?;
    Ok(Param {
        name: name.to_owned(),
        required: p.get("required").and_then(Value::as_bool).unwrap_or(false),
        kind: p
            .get("type")
            .and_then(Value::as_str)
            .map(ParamKind::from_word),
        min: p.get("min").and_then(Value::as_f64),
        max: p.get("max").and_then(Value::as_f64),
        choices: read_choices(p),
        group: text_of(p, "group"),
        label: text_of(p, "label"),
        hint: text_of(p, "hint"),
        default: read_default(p),
        repeats: p.get("repeats").and_then(Value::as_bool).unwrap_or(false),
        order: p.get("order").and_then(Value::as_f64),
        context: text_of(p, "context"),
        source: read_source(p),
        sees: read_sees(command, name, p)?,
        field: text_of(p, "field"),
    })
}

/// `sees`: missing = the parameter names nothing that must be seen; a text = the parameter that carries the kind. Anything else
/// (a number, a flag, `null`) is a FAULT of the file: read as missing it would let a reference through unchecked, so the file is
/// refused as a whole (the wrapper redeems proofs by this word alone).
fn read_sees(command: &str, param: &str, p: &Value) -> Result<Option<String>, CommandsJsonError> {
    match p.get("sees") {
        None => Ok(None),
        Some(Value::String(kind_in)) => Ok(Some(kind_in.clone())),
        Some(_) => Err(CommandsJsonError::Shape(format!(
            "{command}: `sees` of `{param}` is no text"
        ))),
    }
}

/// `human_only`: missing or `false` = a bot may send it; `true` = people only. Anything else (a text, a number, `null`) = people only too:
/// this is the one field of the file where "read as missing" would open a door, so an unclear word closes it.
fn read_human_only(c: &Value) -> bool {
    !matches!(c.get("human_only"), None | Some(Value::Bool(false)))
}

/// `source`: `{ "form", "scope" }`; a missing `form`, a non-text value or a broken template (an open `{`) = `None`; a missing `scope` is an empty template. A variable that names no parameter is kept.
fn read_source(p: &Value) -> Option<ParamSource> {
    let s = p.get("source")?;
    let source = ParamSource::new(text_of(s, "form")?, text_of(s, "scope").unwrap_or_default());
    source.is_valid().then_some(source)
}

fn text_of(p: &Value, key: &str) -> Option<String> {
    p.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// `default`: a list of texts, numbers or flags (read as text), or one such value (= one entry); anything else = empty, an entry of another type is skipped.
fn read_default(p: &Value) -> Vec<String> {
    fn one(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }
    match p.get("default") {
        Some(Value::Array(list)) => list.iter().filter_map(one).collect(),
        Some(v) => one(v).into_iter().collect(),
        None => Vec::new(),
    }
}

/// `one_of`: a list of lists of names; not a list = empty, an inner entry that is not a list is skipped, a non-text name in an inner list is skipped, an inner list left empty is dropped (never a panic, never an error).
fn read_one_of(c: &Value) -> Vec<Vec<String>> {
    c.get("one_of")
        .and_then(Value::as_array)
        .map(|groups| {
            groups
                .iter()
                .filter_map(Value::as_array)
                .map(|g| {
                    g.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .filter(|g| !g.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// `choices`: a list of `{ "value", "label" }`; no list = empty, an entry without both texts is skipped (never a panic, never an error).
fn read_choices(p: &Value) -> Vec<Choice> {
    p.get("choices")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    Some(Choice {
                        value: text_of(c, "value")?,
                        label: text_of(c, "label")?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
