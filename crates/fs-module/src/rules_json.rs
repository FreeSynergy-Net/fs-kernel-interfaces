//! What a kind says about its record rules and owned parts in `catalog/commands.json`, and the package's rights name.
//!
//! Pattern: Value Object + Adapter (JSON in, typed values out; the condition is the ONE flat path form of `ConditionSpec`, so a
//! sheet needs no tree syntax of its own). Per kind: `owned` (names of reference fields whose records go with their owner) and
//! `rules` (`word`, `says` = the NAME of the text object that gives the reason, `spec` = an object of `path: text` pairs read by
//! `ConditionSpec::from_args`). At the top: `rights`, the NAME of the rights rule of the whole module package. A sheet only NAMES a
//! rule, it never writes one. Deviation: none.

use fs_kernel_interfaces::module::Value as Pair;
use fs_kernel_interfaces::object::{CheckedName, ConditionSpec};
use fs_kernel_types::{CommandWord, PartName};
use serde_json::Value;

use crate::commands_json::{CommandsJsonError, list_at, text_at};

/// A rule of one word of a kind: refuse unless `spec` holds, and say why with the text object `says`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredRule {
    /// The function word the rule guards (`delete`, `update` ...).
    pub word: CommandWord,
    /// The name of the text object that says why the word was refused.
    pub says: String,
    /// The condition over the facts of the record.
    pub spec: ConditionSpec,
}

fn shape(what: &str) -> CommandsJsonError {
    CommandsJsonError::Shape(what.to_owned())
}

/// The rules of the kind entry `k` (`about` names it in a refusal).
///
/// # Errors
/// [`CommandsJsonError`]: `rules` is no list, an entry lacks `word`, `says` or a `spec` object of text pairs, or a spec is no
/// condition (too deep, too large, a part missing).
pub(crate) fn read_rules(k: &Value, about: &str) -> Result<Vec<DeclaredRule>, CommandsJsonError> {
    list_at(k, "rules", about)?
        .iter()
        .map(|r| {
            let word = text_at(r, "word", about)?.ok_or_else(|| shape("a rule without `word`"))?;
            let word = CommandWord::parse(&word)
                .map_err(|_| shape("a rule `word` that is no command word"))?;
            let says = text_at(r, "says", about)?.ok_or_else(|| shape("a rule without `says`"))?;
            let pairs = r
                .get("spec")
                .and_then(Value::as_object)
                .ok_or_else(|| shape("a rule without a `spec` object"))?;
            let args = pairs
                .iter()
                .map(|(path, text)| {
                    text.as_str()
                        .map(|t| Pair::new(path, t))
                        .ok_or_else(|| shape("a `spec` pair that is no text"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let spec = ConditionSpec::from_args("", &args)
                .map_err(|_| shape("a `spec` that is no condition"))?
                .ok_or_else(|| shape("an empty `spec`"))?;
            Ok(DeclaredRule { word, says, spec })
        })
        .collect()
}

/// The owned reference fields of the kind entry `k`.
///
/// # Errors
/// [`CommandsJsonError`]: `owned` is no list or holds an entry that is no part name.
pub(crate) fn read_owned(k: &Value, about: &str) -> Result<Vec<PartName>, CommandsJsonError> {
    list_at(k, "owned", about)?
        .iter()
        .map(|f| {
            let text = f
                .as_str()
                .ok_or_else(|| shape("an `owned` entry that is no text"))?;
            PartName::parse(text).map_err(|_| shape("an `owned` entry that is no part name"))
        })
        .collect()
}

/// The name of the rights rule of the module package (`rights` at the top of `commands.json`); `None`: the sheet names none.
///
/// # Errors
/// [`CommandsJsonError`]: the text is no JSON or `rights` is no text.
pub fn read_rights(text: &str) -> Result<Option<String>, CommandsJsonError> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| CommandsJsonError::Json(e.to_string()))?;
    text_at(&root, "rights", "commands.json")
}
