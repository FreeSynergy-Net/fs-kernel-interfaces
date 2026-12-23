//! One field of a kind: the row a person writes in `commands.toml` becomes the `FieldDescription` of fs-kernel-types.
//!
//! Pattern: Adapter (nothing about a field is decided here, the narrowing rules live in the field object; the basic type is spelled by `BasicType::from_word` of fs-kernel-types, so there is no second word list).

use super::fields::{flag_of, text_of};
use super::problem::SheetProblem;
use fs_kernel_types::{BasicType, CheckedName as _, DimensionName, FieldDescription};
use toml::{Table, Value};

fn bad(about: String) -> SheetProblem {
    SheetProblem::new("sheet-field", about)
}

/// The field a row says (its words were checked by the table of known words).
///
/// # Errors
/// The basic type is no word of fs-kernel-types, `dimension` stands on a field that is no `measure`, or it is no dimension name.
pub(crate) fn field_of_row(row: &Table) -> Result<FieldDescription, SheetProblem> {
    let name = text_of(row, "name").unwrap_or_default();
    let basic = text_of(row, "basic")
        .and_then(BasicType::from_word)
        .filter(|b| *b != BasicType::Unknown)
        .ok_or_else(|| {
            bad(format!(
                "field `{name}`: `basic` is no basic type ({})",
                text_of(row, "basic").unwrap_or("missing")
            ))
        })?;
    let mut field = FieldDescription::new(name, basic);
    if flag_of(row, "required") {
        field = field.required();
    }
    if flag_of(row, "multiple") {
        field = field.multiple();
    }
    if flag_of(row, "read_only") {
        field = field.read_only();
    }
    if let Some(label) = text_of(row, "label") {
        field = field.label(label);
    }
    if let Some(target) = text_of(row, "target") {
        field = field.target(target);
    }
    if let Some(dimension) = text_of(row, "dimension") {
        if basic != BasicType::Measure {
            return Err(bad(format!(
                "field `{name}`: `dimension` belongs to a `measure` only"
            )));
        }
        let dimension = DimensionName::parse(dimension).map_err(|e| {
            bad(format!(
                "field `{name}`: `dimension` is no dimension name ({e})"
            ))
        })?;
        field = field.dimension(dimension);
    }
    if let Some(keys) = row.get("choices").and_then(Value::as_array) {
        let keys: Vec<&str> = keys.iter().filter_map(Value::as_str).collect();
        field = field.choices(&keys);
    }
    Ok(field)
}
