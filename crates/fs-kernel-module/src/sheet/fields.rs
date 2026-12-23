//! The machinery of the word tables: one row per known field with the predicate for what it holds; anything not listed is refused.
//!
//! Pattern: Specification (what `commands.toml` may say is data in [`super::tables`], this file only applies it).

use super::problem::SheetProblem;
use std::collections::BTreeSet;
use toml::{Table, Value};

/// One known field of a table: its name, whether it must be there, and what it may hold.
pub(crate) struct Field(
    pub(crate) &'static str,
    pub(crate) bool,
    pub(crate) fn(&Value) -> bool,
);

fn numbers(s: &str, count: usize) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == count
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// `major.minor.patch`, plain numbers.
pub(crate) fn is_semver(s: &str) -> bool {
    numbers(s, 3)
}

/// The oldest host a sheet module needs: `>= x.y` or `>= x.y.z`.
pub(crate) fn host_need(text: &str) -> Option<&str> {
    let version = text.strip_prefix(">= ")?;
    (numbers(version, 2) || numbers(version, 3)).then_some(version)
}

pub(crate) fn word(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}
pub(crate) fn text(v: &Value) -> bool {
    v.is_str()
}
pub(crate) fn flag(v: &Value) -> bool {
    v.is_bool()
}
pub(crate) fn number(v: &Value) -> bool {
    v.is_integer() || v.as_float().is_some_and(f64::is_finite)
}
/// Anything JSON can say: no date-time, no `inf` or `nan` at any depth.
pub(crate) fn plain(v: &Value) -> bool {
    match v {
        Value::Datetime(_) => false,
        Value::Float(f) => f.is_finite(),
        Value::Array(a) => a.iter().all(plain),
        Value::Table(t) => t.values().all(plain),
        _ => true,
    }
}
pub(crate) fn tables(v: &Value) -> bool {
    v.as_array().is_some_and(|a| a.iter().all(Value::is_table))
}
pub(crate) fn names(v: &Value) -> bool {
    let group = |g: &Value| g.as_array().is_some_and(|g| g.iter().all(word));
    v.as_array().is_some_and(|a| a.iter().all(group))
}
/// A flat list of words (`extends`).
pub(crate) fn words(v: &Value) -> bool {
    v.as_array().is_some_and(|a| a.iter().all(word))
}
pub(crate) fn version(v: &Value) -> bool {
    v.as_str().is_some_and(is_semver)
}
pub(crate) fn host_line(v: &Value) -> bool {
    v.as_str().is_some_and(|s| host_need(s).is_some())
}
/// A set version as the contract counts it: a whole number from 1.
pub(crate) fn counted(v: &Value) -> bool {
    v.as_integer()
        .is_some_and(|n| u32::try_from(n).is_ok_and(|n| n > 0))
}
/// The word of the service shell: it opens only on the exact `optional`, so a third word is a mistake.
pub(crate) fn owner_need(v: &Value) -> bool {
    matches!(v.as_str(), Some("optional" | "required"))
}
/// The `[vault]` table: only that it is a table (what it says is read by [`super::vault`]).
pub(crate) fn table(v: &Value) -> bool {
    v.is_table()
}

/// The words a field may say when it takes one of a short list (`expect`). A word outside the list is refused and names the list, because the host would read it as "required" (fail closed) and a typo must not turn into that silently.
const WORDS: &[(&str, &[&str])] = &[("expect", &["none", "required"])];

fn words_of(key: &str) -> Option<&'static [&'static str]> {
    WORDS.iter().find(|w| w.0 == key).map(|w| w.1)
}
pub(crate) fn expect_word(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| words_of("expect").is_some_and(|w| w.contains(&s)))
}

/// Flags of a command that exclude each other (`human_only` with `seat_only`, `seat_only` with `reads`). A flag counts as set when it is `true`; `reads` when it is there.
pub(crate) const COMMAND_EXCLUDES: &[(&str, &str)] =
    &[("human_only", "seat_only"), ("seat_only", "reads")];

/// A command that sets two flags which exclude each other is refused, early and by name.
pub(crate) fn excludes(t: &Table, pairs: &[(&str, &str)], at: &str) -> Result<(), SheetProblem> {
    let set = |k: &str| t.get(k).is_some_and(|v| v.as_bool().unwrap_or(true));
    match pairs.iter().find(|(a, b)| set(a) && set(b)) {
        Some((a, b)) => Err(SheetProblem::new(
            "sheet-flags-exclude",
            format!("{at}: `{a}` and `{b}` exclude each other"),
        )),
        None => Ok(()),
    }
}

/// Every key of `t` is a known field that holds what it may, and every required field is there.
pub(crate) fn known(t: &Table, fields: &[Field], at: &str) -> Result<(), SheetProblem> {
    for (key, value) in t {
        let Some(Field(_, _, fits)) = fields.iter().find(|f| f.0 == key) else {
            return Err(SheetProblem::new(
                "sheet-unknown-field",
                format!("{at}: unknown field `{key}`"),
            ));
        };
        if !fits(value) {
            let allowed =
                words_of(key).map_or(String::new(), |w| format!(" (allowed: {})", w.join(", ")));
            return Err(SheetProblem::new(
                "sheet-wrong-form",
                format!("{at}: `{key}` has the wrong form{allowed}"),
            ));
        }
    }
    match fields.iter().find(|f| f.1 && !t.contains_key(f.0)) {
        Some(f) => Err(SheetProblem::new(
            "sheet-missing-field",
            format!("{at}: `{}` is missing", f.0),
        )),
        None => Ok(()),
    }
}

/// The table rows under `key` (`[[kinds]]`, `[[commands]]` ...); a missing or malformed list has none.
pub(crate) fn rows<'a>(t: &'a Table, key: &str) -> impl Iterator<Item = &'a Table> {
    let list = t.get(key).and_then(Value::as_array);
    list.into_iter().flatten().filter_map(Value::as_table)
}

/// The text of `key` in `t`, if it is one.
pub(crate) fn text_of<'a>(t: &'a Table, key: &str) -> Option<&'a str> {
    t.get(key).and_then(Value::as_str)
}

/// A flag that is `false` when missing.
pub(crate) fn flag_of(t: &Table, key: &str) -> bool {
    t.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Every top-level command of the table stands once: the keys of `[[commands]]`.
pub(crate) fn commands_known(doc: &Table) -> Result<(), SheetProblem> {
    use super::tables::{COMMAND, PARAM};
    let mut keys = BTreeSet::new();
    for c in rows(doc, "commands") {
        let key = text_of(c, "capability").unwrap_or("(no capability)");
        let here = format!("command `{key}`");
        known(c, COMMAND, &here)?;
        excludes(c, COMMAND_EXCLUDES, &here)?;
        for p in rows(c, "params") {
            known(p, PARAM, &format!("{here}, a parameter"))?;
        }
        if !keys.insert(key) {
            return Err(SheetProblem::new(
                "sheet-duplicate",
                format!("{here} is declared twice"),
            ));
        }
    }
    Ok(())
}
