//! The kit row "`names` names a text field": what a kind declares as the name of its records is a field of its type that
//! can be shown as a name.
//!
//! Pattern: Specification (one check, run by every module's own test), like [`crate::check_param_fields`].

use fs_types::FieldDescription;

use crate::sets::{DeclaredKind, SetFault};

/// Checks `names` of every kind against the module's type description. `field_of(kind, field)` gives the field `field`
/// of the type behind [`DeclaredKind::kind`], `None` if the type has no such field. A kind without `names` is not this
/// row's business (it is allowed and shows as unnamed). Empty = green. `about` is `<kind>.<field>`.
///
/// - `names-field-unknown`: the type has no such field (also an empty word).
/// - `names-field-not-text`: its basic type is neither `Text` nor `Name`.
/// - `names-field-repeats`: it takes more than one value, so it does not say which one is the name.
#[must_use]
pub fn check_kind_names(
    kinds: &[DeclaredKind],
    field_of: impl Fn(&str, &str) -> Option<FieldDescription>,
) -> Vec<SetFault> {
    let _ = (kinds, field_of);
    todo!("RN-1 part 2")
}
