//! The kit row "a declared object has a shipped type description": whatever a kind names as the type of its records, the
//! module can answer as a value kind, so a host can always show it.
//!
//! Pattern: Specification (one check, run by every module's own test), like [`crate::check_kind_names`].

use fs_kernel_types::ValueKinds;

use crate::sets::{DeclaredKind, SetFault};

/// Checks `object` of every kind against the type descriptions the module ships (`described`, usually its
/// `fs_kernel_types::TypeRegistry`). A kind without `object` is not this row's business. Empty = green.
/// `about` is `<kind>.<object>`.
///
/// It is opt-in: no suite runs it by itself, a module is held to it from the moment its test calls it.
///
/// - `object-name-bad`: the word cannot name a whole ([`DeclaredKind::value_kind`]).
/// - `object-undescribed`: `described` knows no value kind of that name.
#[must_use]
pub fn check_kind_objects(kinds: &[DeclaredKind], described: &dyn ValueKinds) -> Vec<SetFault> {
    kinds
        .iter()
        .filter_map(|kind| {
            let object = kind.object.as_ref()?;
            let code = match kind.value_kind() {
                Err(_) => "object-name-bad",
                Ok(Some(name)) if described.find(&name).is_none() => "object-undescribed",
                Ok(_) => return None,
            };
            Some(SetFault {
                code,
                about: format!("{}.{object}", kind.kind),
            })
        })
        .collect()
}
