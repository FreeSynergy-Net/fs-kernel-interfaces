//! The `of` key of a field: parsed strictly, written back, and checked at install against the kind graph (fail closed).
//!
//! Pattern: Specification (one case per promise; each row names the mutants it kills).
#![cfg(feature = "conformance")]

use fs_kernel_interfaces::object::{CheckedName as _, KindName};
use fs_kernel_module::{CatalogField, FakeValueKindGraph, ModuleCatalog, ValueKindGraph};
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap()
}

/// The sample with the first field of the first kind turned into `basic` and `of`.
fn with_of(basic: &str, of: &str) -> ModuleCatalog {
    let mut v = sample();
    v["kinds"][0]["fields"][0]["basic"] = json!(basic);
    v["kinds"][0]["fields"][0]["of"] = json!(of);
    ModuleCatalog::parse(&v.to_string()).unwrap()
}

fn graph() -> &'static dyn ValueKindGraph {
    &FakeValueKindGraph
}

fn verdict(
    catalog: &ModuleCatalog,
    graph: Option<&dyn ValueKindGraph>,
) -> Option<(&'static str, String)> {
    catalog
        .check_value_kinds(graph)
        .err()
        .map(|p| (p.code, p.path))
}

#[test]
fn an_of_that_fits_is_accepted() {
    // kills: a check that refuses every `of`
    let catalog = with_of("email", "email-address");
    assert_eq!(verdict(&catalog, Some(graph())), None);
}

#[test]
fn an_unknown_kind_refuses_the_whole_catalog_with_the_place() {
    // kills: an unknown kind read as "no checker, fine"
    let catalog = with_of("text", "no-such-kind");
    assert_eq!(
        verdict(&catalog, Some(graph())),
        Some((
            "catalog-of-unknown-kind",
            "kinds[0].fields[0].of".to_owned()
        ))
    );
}

#[test]
fn a_number_with_an_email_address_is_refused() {
    // kills: `of` used INSTEAD of the basic check (the kit row of the joint answer)
    let catalog = with_of("integer", "email-address");
    assert_eq!(
        verdict(&catalog, Some(graph())),
        Some((
            "catalog-of-basic-mismatch",
            "kinds[0].fields[0].of".to_owned()
        ))
    );
}

#[test]
fn an_of_without_a_graph_is_refused_but_a_catalog_without_of_is_not() {
    // kills: fail open (no graph = unchecked = accepted), and a refusal of catalogs that never said `of`
    let catalog = with_of("email", "email-address");
    assert_eq!(
        verdict(&catalog, None),
        Some(("catalog-of-no-graph", "kinds[0].fields[0].of".to_owned()))
    );
    let plain = ModuleCatalog::parse(SAMPLE).unwrap();
    assert_eq!(verdict(&plain, None), None);
    assert_eq!(verdict(&plain, Some(graph())), None);
}

#[test]
fn a_misspelled_key_is_still_refused_and_a_bad_name_is_no_word() {
    // kills: the strict parser loosened by the new key
    let mut v = sample();
    v["kinds"][0]["fields"][0]["off"] = json!("email-address");
    let said = ModuleCatalog::parse(&v.to_string()).unwrap_err();
    assert_eq!(
        (said.code, said.path.as_str()),
        ("catalog-unknown-key", "kinds[0].fields[0].off")
    );
    let mut v = sample();
    v["kinds"][0]["fields"][0]["of"] = json!("Email Address");
    let said = ModuleCatalog::parse(&v.to_string()).unwrap_err();
    assert_eq!(
        (said.code, said.path.as_str()),
        ("catalog-bad-value", "kinds[0].fields[0].of")
    );
}

#[test]
fn the_parsed_catalog_keeps_of_through_a_round_trip() {
    // kills: the key dropped on reading or on writing, or written when absent
    let catalog = with_of("email", "email-address");
    let field = &catalog.kinds[0].fields[0];
    assert_eq!(
        field.of().map(ToString::to_string).as_deref(),
        Some("email-address")
    );
    assert_eq!(ModuleCatalog::parse(&catalog.to_json()).unwrap(), catalog);
    let plain = ModuleCatalog::parse(SAMPLE).unwrap();
    assert!(!plain.to_json().contains("\"of\""));
}

#[test]
fn the_builder_sets_of_and_the_fake_knows_the_eleven_names() {
    // kills: a builder that drops the kind, a fake that lacks a name of the paper
    let field = catalog_field().with_of(KindName::parse("gtin").unwrap());
    assert_eq!(field.of().map(ToString::to_string).as_deref(), Some("gtin"));
    for name in [
        "email-address",
        "phone-number",
        "date-time",
        "time-zone",
        "language-tag",
        "media-type",
        "geo-point",
        "gtin",
        "quantity",
        "currency-code",
        "decimal-number",
    ] {
        let kind = KindName::parse(name).unwrap();
        assert!(FakeValueKindGraph.basic_of(&kind).is_some(), "{name}");
    }
}

fn catalog_field() -> CatalogField {
    let sample = ModuleCatalog::parse(SAMPLE).unwrap();
    sample.kinds[0].fields[0].clone()
}
