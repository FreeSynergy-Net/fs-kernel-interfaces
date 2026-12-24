//! The `forms` key of a projection: the page forms that may read it, parsed, written back, and failing closed.
//!
//! Pattern: Specification (one case per promise; each row names the mutants it kills).

use fs_kernel_module::ModuleCatalog;
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap()
}

fn refused(edit: impl Fn(&mut Value)) -> (&'static str, String) {
    let mut v = sample();
    edit(&mut v);
    let said = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
    (said.code, said.path)
}

#[test]
fn a_projection_without_the_key_lists_no_form_and_writes_none() {
    // kills: an absent key read as "every form", or written back as an empty list
    let catalog = ModuleCatalog::parse(SAMPLE).unwrap();
    let projection = &catalog.projections.as_ref().unwrap().0[0].1;
    assert_eq!(projection.forms, Vec::new());
    let written: Value = serde_json::from_str(&catalog.to_json()).unwrap();
    assert!(written["projections"]["agenda"].get("forms").is_none());
}

#[test]
fn the_listed_forms_are_parsed_and_survive_a_round_trip() {
    // kills: the key dropped on reading or on writing
    let mut v = sample();
    v["projections"]["agenda"]["forms"] = json!(["rows@1.0.0", "detail@1.2.0"]);
    let catalog = ModuleCatalog::parse(&v.to_string()).unwrap();
    let names: Vec<_> = catalog.projections.as_ref().unwrap().0[0]
        .1
        .forms
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(names, ["rows@1.0.0", "detail@1.2.0"]);
    assert_eq!(ModuleCatalog::parse(&catalog.to_json()).unwrap(), catalog);
}

#[test]
fn a_duplicate_name_or_a_bad_reference_is_refused_with_the_place() {
    // kills: a second reader with other rules than the kind-level one
    let got = refused(|v| {
        v["projections"]["agenda"]["forms"] = json!(["rows@1.0.0", "rows@2.0.0"]);
    });
    assert_eq!(
        got,
        (
            "catalog-bad-forms-ref",
            "projections.agenda.forms[1]".to_owned()
        )
    );
    let got = refused(|v| v["projections"]["agenda"]["forms"] = json!(["rows"]));
    assert_eq!(
        got,
        (
            "catalog-bad-forms-ref",
            "projections.agenda.forms[0]".to_owned()
        )
    );
}

#[test]
fn a_misspelt_sibling_key_is_still_an_unknown_key() {
    // kills: the key list opened up beyond `forms`
    let got = refused(|v| {
        v["projections"]["agenda"]["form"] = json!(["rows@1.0.0"]);
    });
    assert_eq!(
        got,
        ("catalog-unknown-key", "projections.agenda.form".to_owned())
    );
}
