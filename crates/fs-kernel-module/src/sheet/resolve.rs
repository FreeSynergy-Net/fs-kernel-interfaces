//! The kinds of a sheet, resolved: the `[[kinds]]` rows that say `extends` or `field` become `KindSheet`s of fs-kernel-types, ONE batch goes through `TypeRegistry::resolve`.
//!
//! Pattern: Template Method + Adapter (there is no resolver here: the order of parents, the conflict rules and the narrowing rules all live in fs-kernel-types; a refusal is an error of the READ, so a broken sheet is red in the module's own CI and never a surprise at run time).

use super::field_row::field_of_row;
use super::fields::{flag_of, rows, text_of};
use super::model::ResolvedKind;
use super::names::{KindLabel, Mistake, name_problem};
use super::problem::SheetProblem;
use fs_kernel_types::describe::{KindSheet, PublishedKinds, TypeRegistry};
use fs_kernel_types::{CheckedName, KindName, PartName, StandardName, TypeDescription};
use toml::{Table, Value};

fn says_sheet(kind: &Table) -> bool {
    kind.contains_key("extends") || kind.contains_key("field")
}

fn bad(about: String) -> SheetProblem {
    SheetProblem::new("sheet-kind", about)
}

/// The sheet one row says. `standard` and `label` are the words of the row; the module's `contract` and the lower-cased kind name stand in when the row does not say them.
fn sheet_of(row: &Table, module: &str, contract: &str) -> Result<KindSheet, SheetProblem> {
    let key = text_of(row, "kind").unwrap_or_default();
    let object = text_of(row, "object").ok_or_else(|| {
        bad(format!("kind `{key}`: `extends` and `field` need `object` (the name of the kind, `Event`, never the key)"))
    })?;
    let label = text_of(row, "label").map_or_else(|| object.to_ascii_lowercase(), str::to_owned);
    let mut own = TypeDescription::new(
        object,
        module,
        text_of(row, "standard").unwrap_or(contract),
        &label,
    );
    for field in rows(row, "field") {
        own =
            own.field(field_of_row(field).map_err(|p| bad(format!("kind `{key}`: {}", p.about)))?);
    }
    let mut sheet = KindSheet::new(own).map_err(|p| bad(format!("kind `{key}`: {p}")))?;
    let parents = row.get("extends").and_then(Value::as_array);
    for parent in parents.into_iter().flatten().filter_map(Value::as_str) {
        let parent = KindName::parse(parent).map_err(|_| {
            bad(format!(
                "kind `{key}`: `extends` names `{parent}`, which is no kind name"
            ))
        })?;
        sheet = sheet.extends(parent);
    }
    Ok(sheet)
}

/// The fields of `row` that own their parts, the ones inherited through `extends` first (a parent of this sheet is read by its `object` name; a parent from another package is read by the host from that package's own catalog entry). Only a `reference` field owns parts.
///
/// # Errors
/// A refusal naming the kind and the field when `owned` stands on a field that is no reference.
pub(crate) fn owned_parts(
    doc: &Table,
    row: &Table,
    walked: &mut Vec<String>,
) -> Result<Vec<PartName>, SheetProblem> {
    let key = text_of(row, "kind").unwrap_or_default();
    if walked.iter().any(|k| k == key) {
        return Ok(Vec::new());
    }
    walked.push(key.to_owned());
    let mut owned: Vec<PartName> = Vec::new();
    let parents = row.get("extends").and_then(Value::as_array);
    for parent in parents.into_iter().flatten().filter_map(Value::as_str) {
        if let Some(up) = rows(doc, "kinds").find(|r| text_of(r, "object") == Some(parent)) {
            for name in owned_parts(doc, up, walked)? {
                if !owned.contains(&name) {
                    owned.push(name);
                }
            }
        }
    }
    for field in rows(row, "field").filter(|f| flag_of(f, "owned")) {
        let name = text_of(field, "name").unwrap_or_default();
        if text_of(field, "basic") != Some("reference") {
            return Err(SheetProblem::new(
                "sheet-owned-not-reference",
                format!(
                    "kind `{key}`: field `{name}` is `owned` but is no `reference` field (only a reference owns parts)"
                ),
            ));
        }
        let part = PartName::parse(name).map_err(|_| {
            bad(format!(
                "kind `{key}`: owned field `{name}` is no part name"
            ))
        })?;
        if !owned.contains(&part) {
            owned.push(part);
        }
    }
    Ok(owned)
}

/// Resolves every sheet row of `doc` in one batch against `published`: per row (by index) the resolved kind, `None` for a row that says neither `extends` nor `field`.
///
/// # Errors
/// A refusal naming the kind and the problem: a row that cannot be a sheet, or a refusal of `TypeRegistry::resolve`.
pub(crate) fn resolve(
    doc: &Table,
    published: &dyn PublishedKinds,
) -> Result<Vec<Option<ResolvedKind>>, SheetProblem> {
    let module = text_of(doc, "module").unwrap_or_default();
    let contract = text_of(doc, "contract").unwrap_or_default();
    let mut at = Vec::new();
    let mut sheets = Vec::new();
    for (i, row) in rows(doc, "kinds")
        .enumerate()
        .filter(|(_, r)| says_sheet(r))
    {
        let sheet = sheet_of(row, module, contract)?;
        at.push((i, sheet.kind().clone()));
        sheets.push(sheet);
    }
    let mut registry = TypeRegistry::new();
    registry
        .resolve(sheets, published)
        .map_err(|p| SheetProblem::new("sheet-kinds", format!("kinds: {p} ({})", p.code())))?;
    let mut out: Vec<Option<ResolvedKind>> = vec![None; rows(doc, "kinds").count()];
    for (i, kind) in at {
        let done = registry
            .get(kind.as_str())
            .ok_or_else(|| bad("a resolved kind is missing".into()))?;
        out[i] = Some(ResolvedKind {
            standard: StandardName::parse(&done.standard)
                .map_err(|_| name_problem("standard", Mistake::Character))?,
            label: KindLabel::parse(&done.label).map_err(|m| name_problem("label", m))?,
            extends: done.parents().to_vec(),
            fields: done.fields.clone(),
        });
    }
    Ok(out)
}
