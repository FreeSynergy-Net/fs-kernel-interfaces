//! The check of the `[[kinds]]` rows of a sheet: every key known, no kind and no old key twice, the facts of a word only tighten.
//!
//! Pattern: Specification (the checks of one place; the facts may only tighten and must name a word the kind really has, so a typo cannot leave a word unprotected while the sheet looks protected).

use super::fields::{known, rows, text_of};
use super::problem::SheetProblem;
use super::tables::{ABSENT, KIND, KIND_FIELD, OLD_KEY, RULE, SET, WORD_FACT};
use fs_kernel_interfaces::function_sets::FunctionSets;
use std::collections::BTreeSet;
use toml::{Table, Value};

/// The words the kind has: the functions of the sets it joined, less what it declares absent.
fn words_of_kind(kind: &Table) -> BTreeSet<String> {
    let shipped = FunctionSets::shipped();
    let mut words = BTreeSet::new();
    for set in rows(kind, "sets") {
        let name = text_of(set, "set").unwrap_or_default();
        let version = set
            .get("version")
            .and_then(Value::as_integer)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or_default();
        for function in shipped.functions_of(name, version) {
            words.insert(function.word.clone());
        }
    }
    for absent in rows(kind, "absent") {
        if let Some(f) = text_of(absent, "function") {
            words.remove(f);
        }
    }
    words
}

fn weakens(row: &Table, at: &str) -> Result<(), SheetProblem> {
    let weak = |m: String| Err(SheetProblem::new("sheet-fact-weakens", m));
    if row.get("human_only").and_then(Value::as_bool) == Some(false) {
        return weak(format!(
            "{at}: `human_only = false` would weaken the word (a fact can only be set)"
        ));
    }
    match text_of(row, "expect") {
        None | Some("required") => Ok(()),
        Some(other) => weak(format!(
            "{at}: `expect = \"{other}\"` would weaken the word (only `required` raises it)"
        )),
    }
}

fn facts(k: &Table, here: &str) -> Result<(), SheetProblem> {
    let has = words_of_kind(k);
    let mut worded = BTreeSet::new();
    for w in rows(k, "words") {
        let at = format!("{here}, the facts of a word");
        known(w, WORD_FACT, &at)?;
        weakens(w, &at)?;
        let word = text_of(w, "word").unwrap_or_default();
        if !has.contains(word) {
            return Err(SheetProblem::new(
                "sheet-fact-unknown-word",
                format!("{here}: the facts name the word `{word}`, which the kind does not have"),
            ));
        }
        if !worded.insert(word) {
            return Err(SheetProblem::new(
                "sheet-duplicate",
                format!("{here}: the facts of `{word}` are listed twice"),
            ));
        }
    }
    Ok(())
}

/// Every `[[kinds]]` entry and its rows are known; no kind stands twice, no old key stands twice in the package.
pub(crate) fn kinds_known(doc: &Table) -> Result<(), SheetProblem> {
    let mut seen = BTreeSet::new();
    let mut old_keys = BTreeSet::new();
    for k in rows(doc, "kinds") {
        let name = text_of(k, "kind").unwrap_or("(no kind)");
        let here = format!("kind `{name}`");
        known(k, KIND, &here)?;
        for s in rows(k, "sets") {
            known(s, SET, &format!("{here}, a set"))?;
        }
        for a in rows(k, "absent") {
            known(a, ABSENT, &format!("{here}, an absent function"))?;
        }
        for r in rows(k, "rules") {
            known(r, RULE, &format!("{here}, a rule"))?;
        }
        for o in rows(k, "old_keys") {
            known(o, OLD_KEY, &format!("{here}, an old key"))?;
            let key = text_of(o, "key").unwrap_or_default();
            if !old_keys.insert(key) {
                return Err(SheetProblem::new(
                    "sheet-duplicate",
                    format!("{here}: the old key `{key}` is listed twice in the package"),
                ));
            }
        }
        for f in rows(k, "field") {
            known(f, KIND_FIELD, &format!("{here}, a field"))?;
        }
        facts(k, &here)?;
        if !seen.insert(name) {
            return Err(SheetProblem::new(
                "sheet-duplicate",
                format!("{here} is declared twice"),
            ));
        }
    }
    Ok(())
}
