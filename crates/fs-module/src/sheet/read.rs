//! `read_sheet`: the ONE reader of a module's `commands.toml`.
//!
//! Pattern: Parse, don't validate (the text is read once into a [`Sheet`]; the word tables are the only place that knows the TOML keys; the commands and kinds are read by the same readers the host uses for `commands.json`, so there is no second reading of a command).

use super::fields::{commands_known, known, rows, text_of};
use super::kinds_known::kinds_known;
use super::limits::{check_counts, check_text, place_of};
use super::model::{ModuleNeed, OldKey, ParentPin, Sheet, SheetKind};
use super::names::{ContractName, HostNeed, ModuleName, RightsName, name_problem, plain_version};
use super::problem::SheetProblem;
use super::resolve::{owned_parts, resolve};
use super::set_checks::check_against_sets;
use super::tables::{PARENT, TOP};
use super::vault::runs_with;
use crate::catalog::{FieldFact, check_grants, commands_in, kinds_in};
use crate::declared::CommandKind;
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use fs_kernel_signing::Digest;
use fs_kernel_types::CommandWord;
use fs_kernel_types::describe::{BaseKinds, PublishedKinds};
use toml::Table;

/// The text of a required header word; its absence is a refusal, never an empty name.
fn required<'a>(t: &'a Table, key: &str, at: &str) -> Result<&'a str, SheetProblem> {
    text_of(t, key).ok_or_else(|| {
        SheetProblem::new("sheet-missing-field", format!("{at}: `{key}` is missing"))
    })
}

fn version_of(text: &str, field: &str) -> Result<Version, SheetProblem> {
    Version::parse(text)
        .ok_or_else(|| SheetProblem::new("sheet-name", format!("`{field}` is not a version x.y.z")))
}

/// A pinned digest: exactly 64 LOWER-case hex digits (a sha256), never any other text.
fn digest_of(text: &str) -> Result<Digest, SheetProblem> {
    let bad = || {
        SheetProblem::new(
            "sheet-name",
            "`parents.digest` is no sha256 in lower-case hex",
        )
    };
    if text.bytes().any(|b| b.is_ascii_uppercase()) {
        return Err(bad());
    }
    // a pin may be written `sha256-<hex>` or `sha256:<hex>`; the object holds the hex only
    let hex = text
        .strip_prefix("sha256-")
        .or_else(|| text.strip_prefix("sha256:"))
        .unwrap_or(text);
    if hex.trim() != hex {
        return Err(bad());
    }
    Digest::parse(hex).map_err(|_| bad())
}

fn module_of(text: &str, field: &str) -> Result<ModuleName, SheetProblem> {
    ModuleName::parse(text).map_err(|m| name_problem(field, m))
}

fn parents_of(doc: &Table) -> Result<Vec<ParentPin>, SheetProblem> {
    rows(doc, "parents")
        .map(|row| {
            known(row, PARENT, "parents")?;
            Ok(ParentPin {
                module: module_of(required(row, "module", "parents")?, "parents.module")?,
                version: version_of(required(row, "version", "parents")?, "parents.version")?,
                digest: digest_of(required(row, "digest", "parents")?)?,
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
            let module = module_of(module, "requires.module")?;
            let required = row
                .get("required")
                .and_then(toml::Value::as_bool)
                .ok_or_else(|| bad("an entry has no `required` flag"))?;
            let at_least = match row.get("at_least") {
                None => None,
                Some(v) => Some(
                    v.as_str()
                        .and_then(plain_version)
                        .ok_or_else(|| bad("`at_least` is not x.y.z"))?,
                ),
            };
            Ok(ModuleNeed {
                module,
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
    check_text(text)?;
    let doc: Table = toml::from_str(text).map_err(|e| {
        // line and column only: the text of the line may hold a secret-looking value
        let (line, column) = e.span().map_or((0, 0), |s| place_of(text, s.start));
        SheetProblem::new(
            "sheet-toml",
            format!("not TOML at line {line}, column {column}"),
        )
    })?;
    check_counts(&doc)?;
    known(&doc, TOP, "top level")?;
    commands_known(&doc)?;
    kinds_known(&doc)?;
    let runs_with = runs_with(&doc)?;
    let tree =
        serde_json::to_value(&doc).map_err(|e| SheetProblem::new("sheet-toml", e.to_string()))?;
    let wrong = |e: crate::CatalogProblem| SheetProblem::new("sheet-read", e.to_string());
    let catalog_commands = commands_in(&tree).map_err(wrong)?;
    let commands: Vec<_> = catalog_commands
        .iter()
        .map(|c| c.declared(CommandKind::default()))
        .collect();
    let declared: Vec<_> = kinds_in(&tree)
        .map_err(wrong)?
        .iter()
        .map(crate::CatalogKind::declared)
        .collect();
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
    check_grants(&catalog_commands, |object| {
        let kind = kinds.iter().find(|k| {
            k.declared
                .object
                .as_ref()
                .is_some_and(|o| o.as_str() == object)
        })?;
        Some(
            kind.resolved
                .iter()
                .flat_map(|r| &r.fields)
                .map(|f| FieldFact {
                    name: &f.name,
                    basic: f.basic,
                    target: &f.target,
                })
                .collect(),
        )
    })
    .map_err(wrong)?;
    check_against_sets(&kinds, &commands, &FunctionSets::shipped())?;
    Ok(Sheet {
        module: module_of(required(&doc, "module", "top level")?, "module")?,
        contract: ContractName::parse(required(&doc, "contract", "top level")?)
            .map_err(|m| name_problem("contract", m))?,
        contract_version: version_of(
            required(&doc, "contract_version", "top level")?,
            "contract_version",
        )?,
        commands,
        kinds,
        parents: parents_of(&doc)?,
        requires: needs_of(&doc)?,
        form_source_level: form_source_level(&doc)?,
        host: text_of(&doc, "host")
            .map(|h| {
                HostNeed::parse(h)
                    .ok_or_else(|| SheetProblem::new("sheet-name", "`host` is not `>= x.y`"))
            })
            .transpose()?,
        rights: text_of(&doc, "rights")
            .map(|r| RightsName::parse(r).map_err(|m| name_problem("rights", m)))
            .transpose()?,
        owner_optional: text_of(&doc, "owner") == Some("optional"),
        runs_with,
    })
}
