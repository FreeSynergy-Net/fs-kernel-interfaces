//! Reference by name (RN-1): `kinds[].names`, `Named` and the kit row. CASE LIST ONLY, the tests come with the bodies.
//!
//! Pattern: none (test).
//!
//! Reader (`read_kinds`):
//! 1. `names: "title"` is read; no `names` = `None` (an old `commands.json` stays valid).
//! 2. `names` present and no text (`1`, `null`, list, object) refuses the file.
//! 3. `names` does not change rule 23: `check_sets` gives the same faults with and without it.
//!
//! Builder: 4. `DeclaredKind::named_by` sets the field and keeps kind, sets and absent.
//!
//! Kit row (`check_kind_names`):
//! 5. no `names` = green, `field_of` is not asked.
//! 6. a single `Text` field and a single `Name` field are green.
//! 7. unknown field and empty word = `names-field-unknown`.
//! 8. `Reference`, `Email`, `Choice`, `Integer` = `names-field-not-text`.
//! 9. a `multiple` text field = `names-field-repeats`.
//! 10. one fault per faulty kind, `about` = `<kind>.<field>`; `field_of` gets that kind, not another.
//!
//! `Named`:
//! 11. `shown` has no detail and `asker` false; `with_detail` and `of_asker` set exactly their field.
//! 12. `with_detail` and `of_asker` leave `Gone` and `NotShown` unchanged (no text gets into them).
//! 13. from outside the crate a `match` needs a wildcard arm and `..` in `Shown` (in `non_exhaustive.rs`).
