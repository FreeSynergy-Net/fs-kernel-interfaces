//! The kit rows of `grants` on a command: a SECURITY key, so every word is typed and every refusal has its CODE and PATH.
//!
//! Pattern: Specification (one case per promise; the sheet and the JSON catalog share the one reader).

use fs_kernel_module::{ModuleCatalog, read_sheet};
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap()
}

/// The sample with `edit` applied, refused: the code and the path.
fn refused(edit: impl Fn(&mut Value)) -> (&'static str, String) {
    let mut v = sample();
    edit(&mut v);
    let said = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
    (said.code, said.path)
}

fn grant(v: &mut Value, grant: &Value) {
    v["commands"][0]["grants"] = json!([grant]);
}

#[test]
fn a_grant_is_read_typed() {
    let catalog = ModuleCatalog::parse(SAMPLE).expect("reads");
    let grants = &catalog.commands[0].grants;
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].field.to_string(), "maintainer");
    let gains: Vec<_> = grants[0].gains.iter().map(ToString::to_string).collect();
    assert_eq!(gains, ["tasks.sync", "tasks.list"]);
}

#[test]
fn no_grants_is_sight_only_and_is_not_written() {
    let catalog = ModuleCatalog::parse(SAMPLE).expect("reads");
    assert_eq!(catalog.commands[1].grants.len(), 0);
    assert!(catalog.to_value()["commands"][1].get("grants").is_none());
    let mut v = sample();
    v["commands"][0]["grants"] = json!([]);
    let read = ModuleCatalog::parse(&v.to_string()).expect("an empty list reads");
    assert_eq!(read.commands[0].grants.len(), 0);
}

#[test]
fn a_grant_round_trips() {
    let catalog = ModuleCatalog::parse(SAMPLE).expect("reads");
    assert_eq!(ModuleCatalog::parse(&catalog.to_json()).unwrap(), catalog);
    assert_eq!(
        catalog.to_value()["commands"][0]["grants"],
        sample()["commands"][0]["grants"]
    );
}

#[test]
fn a_field_the_kind_does_not_have_is_refused() {
    let got = refused(|v| grant(v, &json!({ "field": "nobody", "gains": ["tasks.list"] })));
    assert_eq!(
        got,
        (
            "catalog-grant-unknown-field",
            "commands[0].grants[0].field".to_owned()
        )
    );
}

#[test]
fn a_command_of_a_kind_the_catalog_does_not_hold_is_refused() {
    let got = refused(|v| {
        v["commands"][0]["object"] = "Stranger".into();
        grant(
            v,
            &json!({ "field": "maintainer", "gains": ["tasks.list"] }),
        );
    });
    assert_eq!(got.0, "catalog-grant-unknown-field");
}

#[test]
fn a_field_that_names_no_person_is_refused() {
    // `parent` is a reference to a Task, `title` is no reference
    for field in ["parent", "title"] {
        let got = refused(|v| grant(v, &json!({ "field": field, "gains": ["tasks.list"] })));
        assert_eq!(
            got,
            (
                "catalog-grant-not-person-field",
                "commands[0].grants[0].field".to_owned()
            ),
            "{field}"
        );
    }
}

#[test]
fn a_reference_to_a_profile_names_a_person() {
    let mut v = sample();
    grant(
        &mut v,
        &json!({ "field": "capacity", "gains": ["tasks.list"] }),
    );
    assert!(ModuleCatalog::parse(&v.to_string()).is_ok());
}

#[test]
fn gains_must_be_there_whole_and_without_a_duplicate() {
    for (gains, why) in [
        (json!([]), "empty"),
        (json!(["tasks.list", "tasks.list"]), "duplicate"),
        (json!(["Not A Key"]), "no command key"),
        (json!("tasks.list"), "no list"),
    ] {
        let got = refused(|v| grant(v, &json!({ "field": "maintainer", "gains": gains })));
        assert!(got.1.starts_with("commands[0].grants[0].gains"), "{why}");
        assert!(
            got.0 == "catalog-bad-value" || got.0 == "catalog-wrong-type",
            "{why}"
        );
    }
    let got = refused(|v| grant(v, &json!({ "field": "maintainer" })));
    assert_eq!(got.1, "commands[0].grants[0].gains");
}

#[test]
fn the_same_field_twice_and_an_unknown_inner_key_are_refused() {
    let got = refused(|v| {
        v["commands"][0]["grants"] = json!([
            { "field": "maintainer", "gains": ["tasks.list"] },
            { "field": "maintainer", "gains": ["tasks.sync"] }
        ]);
    });
    assert_eq!(
        got,
        ("catalog-bad-value", "commands[0].grants[1]".to_owned())
    );
    let got = refused(|v| {
        v["commands"][0]["grants"][0]["right"] = "edit".into();
    });
    assert_eq!(
        got,
        (
            "catalog-unknown-key",
            "commands[0].grants[0].right".to_owned()
        )
    );
}

const SHEET: &str = r#"
module = "shelf"
contract = "own-contract"
contract_version = "0.1.0"
commands = [
  { capability = "book.read", object = "Book", activity = "Read" },
  { capability = "book.lend", object = "Book", activity = "Update", grants = [ { field = "borrower", gains = ["book.read"] } ] },
]
[[kinds]]
kind = "book"
object = "Book"
extends = ["Object"]
field = [
  { name = "borrower", basic = "reference", target = "Person", label = "book.borrower" },
  { name = "title", basic = "text", label = "book.title" },
]
"#;

#[test]
fn a_sheet_says_grants_and_the_same_reader_checks_them() {
    let sheet = read_sheet(SHEET).expect("reads");
    assert_eq!(sheet.commands.len(), 2);
    for (from, to, code) in [
        ("field = \"borrower\"", "field = \"title\"", "sheet-read"),
        ("field = \"borrower\"", "field = \"ghost\"", "sheet-read"),
        ("gains = [\"book.read\"]", "gains = []", "sheet-read"),
        (
            "gains = [\"book.read\"]",
            "gains = [\"book.read\"], right = \"x\"",
            "sheet-read",
        ),
    ] {
        let text = SHEET.replace(from, to);
        assert_eq!(read_sheet(&text).expect_err("refused").code, code, "{to}");
    }
}
