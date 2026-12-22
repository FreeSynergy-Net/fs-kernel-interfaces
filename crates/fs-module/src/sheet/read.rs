//! `read_sheet`: the ONE reader of a module's `commands.toml`.
//!
//! Pattern: Parse, don't validate (the text is read once into a [`Sheet`]; the word tables are the only place that knows the TOML keys; the commands and kinds are read by the same readers the host uses for `commands.json`, so there is no second reading of a command).

use super::fields::{commands_known, known, rows, text_of};
use super::kinds_known::kinds_known;
use super::model::{ModuleNeed, OldKey, ParentPin, Sheet, SheetKind};
use super::problem::SheetProblem;
use super::resolve::{owned_parts, resolve};
use super::set_checks::check_against_sets;
use super::tables::{PARENT, TOP};
use super::vault::runs_with;
use crate::commands_json::commands_in;
use crate::declared::CommandKind;
use crate::sets::kinds_in;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use fs_types::CommandWord;
use fs_types::describe::{BaseKinds, PublishedKinds};
use toml::Table;

fn owned_text(t: &Table, key: &str) -> String {
    text_of(t, key).unwrap_or_default().to_owned()
}

fn parents_of(doc: &Table) -> Result<Vec<ParentPin>, SheetProblem> {
    rows(doc, "parents")
        .map(|row| {
            known(row, PARENT, "parents")?;
            Ok(ParentPin {
                module: owned_text(row, "module"),
                version: owned_text(row, "version"),
                digest: owned_text(row, "digest"),
            })
        })
        .collect()
}

fn needs_of(doc: &Table) -> Result<Vec<ModuleNeed>, SheetProblem> {
    let bad = |m: &str| SheetProblem::new("sheet-requires", format!("requires: {m}"));
    let Some(list) = doc.get("requires") else {
        return Ok(Vec::new());
    };
    let list = list
        .as_array()
        .ok_or_else(|| bad("is no list of `{ module, required }` rows"))?;
    list.iter()
        .map(|row| {
            let row = row.as_table().ok_or_else(|| bad("an entry is no table"))?;
            if let Some(key) = row
                .keys()
                .find(|k| !matches!(k.as_str(), "module" | "required" | "at_least"))
            {
                return Err(bad(&format!("unknown field `{key}`")));
            }
            let module = text_of(row, "module").ok_or_else(|| bad("an entry has no `module`"))?;
            let required = row
                .get("required")
                .and_then(toml::Value::as_bool)
                .ok_or_else(|| bad("an entry has no `required` flag"))?;
            let at_least = match row.get("at_least") {
                None => None,
                Some(v) => Some(
                    v.as_str()
                        .filter(|s| super::fields::is_semver(s))
                        .ok_or_else(|| bad("`at_least` is not x.y.z"))?
                        .to_owned(),
                ),
            };
            Ok(ModuleNeed {
                module: module.to_owned(),
                required,
                at_least,
            })
        })
        .collect()
}

fn form_source_level(doc: &Table) -> Result<Option<u32>, SheetProblem> {
    doc.get("form_source_level")
        .map(|l| {
            l.as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n >= 1)
                .ok_or_else(|| {
                    SheetProblem::new(
                        "sheet-form-source-level",
                        "form_source_level must be a whole number >= 1",
                    )
                })
        })
        .transpose()
}

fn old_keys_of(kind: &Table) -> Result<Vec<OldKey>, SheetProblem> {
    rows(kind, "old_keys")
        .map(|row| {
            let word = text_of(row, "word").unwrap_or_default();
            let key = text_of(row, "key").unwrap_or_default();
            let bad = |m: String| SheetProblem::new("sheet-old-key", m);
            Ok(OldKey {
                word: CommandWord::parse(word)
                    .map_err(|_| bad(format!("old key word `{word}` is no command word")))?,
                key: CommandKey::parse(key)
                    .map_err(|_| bad(format!("old key `{key}` is no command key")))?,
            })
        })
        .collect()
}

/// Reads a `commands.toml` whose kinds extend only the base kind and each other.
///
/// # Errors
/// [`SheetProblem`]: the text is no TOML, a key is unknown, a field has the wrong form, a required field is missing, something stands twice, two flags exclude each other, or a kind cannot be resolved.
pub fn read_sheet(text: &str) -> Result<Sheet, SheetProblem> {
    read_sheet_with(text, &BaseKinds)
}

/// [`read_sheet`] with the kinds published elsewhere (`published`): the parents of a `[[kinds]]` row that says `extends` are looked up there when the file does not hold them.
///
/// # Errors
/// As [`read_sheet`].
pub fn read_sheet_with(text: &str, published: &dyn PublishedKinds) -> Result<Sheet, SheetProblem> {
    let doc: Table =
        toml::from_str(text).map_err(|e| SheetProblem::new("sheet-toml", e.to_string()))?;
    known(&doc, TOP, "top level")?;
    commands_known(&doc)?;
    kinds_known(&doc)?;
    let runs_with = runs_with(&doc)?;
    let tree =
        serde_json::to_value(&doc).map_err(|e| SheetProblem::new("sheet-toml", e.to_string()))?;
    let wrong = |e: crate::CommandsJsonError| SheetProblem::new("sheet-read", e.to_string());
    let commands = commands_in(&tree, |_| CommandKind::default()).map_err(wrong)?;
    let declared = kinds_in(&tree).map_err(wrong)?;
    let mut resolved = resolve(&doc, published)?.into_iter();
    let mut kinds = Vec::new();
    for (row, mut declared) in rows(&doc, "kinds").zip(declared) {
        declared.owned = owned_parts(&doc, row, &mut Vec::new())?;
        declared.value_kind().map_err(|e| {
            SheetProblem::new(
                "sheet-kind-object",
                format!("kind `{}`: `object`: {e:?}", declared.kind),
            )
        })?;
        kinds.push(SheetKind {
            declared,
            old_keys: old_keys_of(row)?,
            resolved: resolved.next().flatten(),
        });
    }
    check_against_sets(&kinds, &commands, &FunctionSets::shipped())?;
    Ok(Sheet {
        module: owned_text(&doc, "module"),
        contract: owned_text(&doc, "contract"),
        contract_version: owned_text(&doc, "contract_version"),
        commands,
        kinds,
        parents: parents_of(&doc)?,
        requires: needs_of(&doc)?,
        form_source_level: form_source_level(&doc)?,
        host: text_of(&doc, "host").map(str::to_owned),
        rights: text_of(&doc, "rights").map(str::to_owned),
        owner_optional: text_of(&doc, "owner") == Some("optional"),
        runs_with,
    })
}
