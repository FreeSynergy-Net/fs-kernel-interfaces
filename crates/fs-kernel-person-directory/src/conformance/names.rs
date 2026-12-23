//! Rules of the names read (`people.names.get`, `people.names.find`), run against the text a provider answers.
//!
//! Pattern: Template method (rules as plain checks collected in a `Report`).

use super::Report;
use crate::names::{PersonNamesAnswer, PersonNamesPage};

/// The only keys a names answer may carry: `get` has `person`, `name`, `agent`; `find` has `person`, `name` and `cursor`.
const GET_KEYS: [&str; 3] = ["person", "name", "agent"];
const FIND_KEYS: [&str; 3] = ["person", "name", "cursor"];

fn only_keys(text: &str, allowed: &[&str]) -> bool {
    text.lines()
        .filter(|l| !l.is_empty())
        .all(|l| l.split_once('=').is_some_and(|(k, _)| allowed.contains(&k)))
}

/// Check what a provider answered for `get` and `find`: both parse by the grammar, and neither returns a fact field (no
/// `supervised`, no contact, no note, no `agent` in a `find` row). Names rows are the only data that leaves.
#[must_use]
pub fn run_names_conformance(get_answer: &str, find_answer: &str) -> Report {
    let mut r = Report::default();
    r.ensure(
        PersonNamesAnswer::parse(get_answer).is_ok(),
        "names: a get answer parses by the grammar",
    );
    r.ensure(
        PersonNamesPage::parse(find_answer).is_ok(),
        "names: a find answer parses by the grammar",
    );
    r.ensure(
        only_keys(get_answer, &GET_KEYS) && only_keys(find_answer, &FIND_KEYS),
        "names: a names answer returns no fact field",
    );
    r
}
