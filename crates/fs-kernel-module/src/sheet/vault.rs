//! The `[vault]` table of a sheet: the entry kinds a module may run with.
//!
//! Pattern: Parse, don't validate (the table is read once into `EntryKind`s; a bad word is a refusal of the sheet, never dropped).

use super::problem::SheetProblem;
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_interfaces::vault::EntryKind;
use toml::{Table, Value};

/// The one word the vault table knows.
const RUNS_WITH: &str = "runs_with";

fn refuse(about: String) -> SheetProblem {
    SheetProblem::new("sheet-vault", about)
}

/// The entry kinds the `[vault]` table of `doc` says; empty when it has no such table. Strict: a table that is none, a key other than `runs_with`, a `runs_with` that is no list, an entry that is no word, a word that is no entry kind or stands twice are each refused.
pub(crate) fn runs_with(doc: &Table) -> Result<Vec<EntryKind>, SheetProblem> {
    let Some(vault) = doc.get("vault") else {
        return Ok(Vec::new());
    };
    let table = vault
        .as_table()
        .ok_or_else(|| refuse("vault: is no table".into()))?;
    if let Some(key) = table.keys().find(|k| k.as_str() != RUNS_WITH) {
        return Err(refuse(format!("vault: unknown field `{key}`")));
    }
    let Some(list) = table.get(RUNS_WITH) else {
        return Ok(Vec::new());
    };
    let items = list
        .as_array()
        .ok_or_else(|| refuse(format!("vault: `{RUNS_WITH}` is no list")))?;
    let mut seen: Vec<EntryKind> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let word = Value::as_str(item)
            .ok_or_else(|| refuse(format!("vault: entry {index} of `{RUNS_WITH}` is no word")))?;
        let kind = EntryKind::parse(word).map_err(|_| {
            refuse(format!(
                "vault: `{RUNS_WITH}` names `{word}`, which is no entry kind"
            ))
        })?;
        if seen.contains(&kind) {
            return Err(refuse(format!("vault: `{RUNS_WITH}` names `{word}` twice")));
        }
        seen.push(kind);
    }
    Ok(seen)
}
