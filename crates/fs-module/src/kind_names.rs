//! The kit row "`names` names a text field": what a kind declares as the name of its records is a field of its type that
//! can be shown as a name, and somebody can read it.
//!
//! Pattern: Specification (one check, run by every module's own test), like [`crate::check_param_fields`].

use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::module::READ_SET;
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_types::{BasicType, FieldDescription};

use crate::sets::{DeclaredKind, SetFault};

/// Checks `names` of every kind against the module's type description. `field_of(object, field)` gives the field `field`
/// of the type description `object` ([`DeclaredKind::object`], never [`DeclaredKind::kind`]), `None` if that type has no
/// such field. A kind without `names` is not this row's business (it is allowed and shows as unnamed). Empty = green.
/// `about` is `<kind>.<field>`, and `<kind>` for `names-without-object`.
///
/// A green field is a single `Text`, shown as is, or a single `Name` (`JSContact` Name, RFC 9553), shown as
/// `fs_kernel_types::Name::display()` (the full name, else the components joined). `MultilineText`, `Email` and `Key` are red
/// on purpose: an address or a key is no name and is more sensitive.
///
/// - `names-not-readable`: nobody could answer the name: the kind does not join `records.read` (directly or through a
///   set that includes it) or declares `get` absent.
/// - `names-without-object`: `object` is missing, so the field cannot be looked up and a reference cannot be
///   routed to the kind. No field code follows.
/// - `names-field-unknown`: the type has no such field (also an empty word).
/// - `names-field-not-text`: its basic type is neither `Text` nor `Name`.
/// - `names-field-repeats`: it takes more than one value, so it does not say which one is the name.
#[must_use]
pub fn check_kind_names(
    kinds: &[DeclaredKind],
    field_of: impl Fn(&str, &str) -> Option<FieldDescription>,
) -> Vec<SetFault> {
    let sets = FunctionSets::shipped();
    let mut faults = Vec::new();
    let mut fail = |code: &'static str, about: String| faults.push(SetFault { code, about });
    for kind in kinds {
        let Some(field) = kind.names.as_deref() else {
            continue;
        };
        let about = format!("{}.{field}", kind.kind);
        let joins_read = kind
            .sets
            .iter()
            .any(|s| s.name == READ_SET || sets.includes(&s.name, READ_SET));
        if !joins_read || kind.absent.iter().any(|a| a.function == "get") {
            fail("names-not-readable", about.clone());
        }
        let Some(object) = kind.object.as_ref().map(CheckedName::as_str) else {
            fail("names-without-object", kind.kind.to_string());
            continue;
        };
        match field_of(object, field).filter(|_| !field.is_empty()) {
            None => fail("names-field-unknown", about),
            Some(f) if !matches!(f.basic, BasicType::Text | BasicType::Name) => {
                fail("names-field-not-text", about);
            }
            Some(f) if f.multiple => fail("names-field-repeats", about),
            Some(_) => {}
        }
    }
    faults
}
