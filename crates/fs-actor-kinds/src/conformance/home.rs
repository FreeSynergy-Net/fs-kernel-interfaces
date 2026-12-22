//! The rows of the key of a home.
//!
//! Pattern: Template Method (a fixed list of rows) - the key has no implementor, so the rows run against the type itself.

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::{Fault, Rows};
use crate::{ACTOR_KEY_MAX, HomeKey};

/// Rows of [`HomeKey`]: `home-person` and `home-group` (the well-known keys are exactly `person` and `group`),
/// `home-equal` (equal text, equal key; a parse of the text gives the well-known key back), `home-form` (a hyphenated
/// package name is a key), `home-empty`, `home-long`, `home-character` (upper case, space, dot at the ends, leading digit,
/// double or trailing hyphen are refused).
#[must_use]
pub fn check_home_keys() -> Vec<Fault> {
    let mut rows = Rows::default();
    rows.check(
        HomeKey::person().as_str() == "person",
        "home-person",
        &HomeKey::person(),
    );
    rows.check(
        HomeKey::group().as_str() == "group",
        "home-group",
        &HomeKey::group(),
    );
    rows.check(
        HomeKey::parse("person").as_ref() == Ok(&HomeKey::person())
            && HomeKey::person() != HomeKey::group(),
        "home-equal",
        &"person",
    );
    rows.check(
        HomeKey::parse("fs-module-workflow").is_ok(),
        "home-form",
        &"fs-module-workflow",
    );
    rows.check(
        HomeKey::parse("") == Err(TypeProblem::Empty),
        "home-empty",
        &"",
    );
    let long = "a".repeat(ACTOR_KEY_MAX + 1);
    rows.check(
        HomeKey::parse(&long) == Err(TypeProblem::TooLong),
        "home-long",
        &"too long",
    );
    for bad in [
        "Person", "per son", ".person", "person.", "1person", "per--son", "person-", "per_son",
    ] {
        rows.check(
            HomeKey::parse(bad) == Err(TypeProblem::Character),
            "home-character",
            &bad,
        );
    }
    rows.0
}
