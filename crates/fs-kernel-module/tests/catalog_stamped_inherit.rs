//! The inheritance of `stamped` and `append_only`: a child kind takes the stamps and the mark of its parents in the same document.
//!
//! Pattern: Specification (one case per promise; each row names the mutants it kills).

use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_module::{ModuleCatalog, StampSource};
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

/// Adds a child kind `Sub` of `Task` (the fields of Task copied: a catalog kind holds its inherited fields).
fn with_child(v: &mut Value, own: &Value) {
    let mut child = json!({ "kind": "sub", "object": "Sub", "extends": ["Task"] });
    child["fields"] = v["kinds"][0]["fields"].clone();
    for (key, value) in own.as_object().unwrap() {
        child[key] = value.clone();
    }
    v["kinds"].as_array_mut().unwrap().push(child);
}

#[test]
fn a_child_gets_the_stamps_and_the_mark_of_its_parent() {
    let mut v = sample();
    v["kinds"][0]["stamped"] = json!({ "percent": "now" });
    v["kinds"][0]["append_only"] = true.into();
    with_child(&mut v, &json!({}));
    let catalog = ModuleCatalog::parse(&v.to_string()).unwrap();
    let child = &catalog.kinds[catalog.kinds.len() - 1];
    assert!(child.append_only());
    let got: Vec<_> = child
        .stamped()
        .map(|(f, s)| (f.as_str(), s.word()))
        .collect();
    assert_eq!(got, [("percent", "now")]);
}

#[test]
fn a_child_overrides_a_stamp_within_the_same_word_and_adds_its_own() {
    let mut v = sample();
    v["kinds"][0]["stamped"] =
        json!({ "percent": { "sequence": { "within": "progress" } }, "progress": "initiator" });
    with_child(
        &mut v,
        &json!({ "stamped": { "percent": { "sequence": { "within": "outcome" } }, "outcome": "now" } }),
    );
    let catalog = ModuleCatalog::parse(&v.to_string()).unwrap();
    let child = &catalog.kinds[catalog.kinds.len() - 1];
    let got: Vec<_> = child
        .stamped()
        .map(|(f, s)| (f.as_str(), s.word(), s.within()))
        .collect();
    assert_eq!(
        got,
        [
            ("outcome", "now", None),
            ("percent", "sequence", Some("outcome")),
            ("progress", "initiator", None)
        ]
    );
    // the parent keeps its own
    assert_eq!(catalog.kinds[0].stamped[1].1, StampSource::Initiator);
    assert_eq!(catalog.kinds[0].stamped[0].1.within(), Some("progress"));
    assert!(!child.append_only());
    // and the merged kind survives a round trip
    assert_eq!(ModuleCatalog::parse(&catalog.to_json()).unwrap(), catalog);
}

#[test]
fn a_child_cannot_change_the_source_word_of_an_inherited_stamp() {
    // `initiator` -> `now` would be a silent downgrade of who wrote the record; kills: override of any source allowed
    for (parent, child) in [
        (json!("initiator"), json!("now")),
        (json!("now"), json!("initiator")),
        (
            json!("now"),
            json!({ "sequence": { "within": "progress" } }),
        ),
    ] {
        let mut v = sample();
        v["kinds"][0]["stamped"] = json!({ "percent": parent });
        with_child(&mut v, &json!({ "stamped": { "percent": child } }));
        let index = v["kinds"].as_array().unwrap().len() - 1;
        let got = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
        assert_eq!(
            (got.code, got.path),
            (
                "catalog-stamp-source-changed",
                format!("kinds[{index}].stamped.percent")
            )
        );
    }
}

#[test]
fn a_child_cannot_switch_append_only_off() {
    let mut v = sample();
    v["kinds"][0]["append_only"] = true.into();
    with_child(&mut v, &json!({ "append_only": false }));
    let index = v["kinds"].as_array().unwrap().len() - 1;
    let got = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
    assert_eq!(
        (got.code, got.path),
        (
            "catalog-append-only-cleared",
            format!("kinds[{index}].append_only")
        )
    );
    // a child may say `false` when the parent is not append-only, and `true` always
    let mut ok = sample();
    with_child(&mut ok, &json!({ "append_only": false }));
    assert!(ModuleCatalog::parse(&ok.to_string()).is_ok());
    let mut ok = sample();
    with_child(&mut ok, &json!({ "append_only": true }));
    assert!(ModuleCatalog::parse(&ok.to_string()).unwrap().kinds[2].append_only());
}

#[test]
fn a_child_without_own_fields_inherits_from_the_document() {
    // `Board` of the sample extends `Task` and lists no field of its own
    let mut v = sample();
    v["kinds"][0]["stamped"] = json!({ "percent": "now" });
    v["kinds"][1]["stamped"] = json!({ "percent": "now" });
    let catalog = ModuleCatalog::parse(&v.to_string()).unwrap();
    assert_eq!(
        catalog.kinds[1].stamped().next().map(|(_, s)| s.word()),
        Some("now")
    );
    let got = refused(|v| v["kinds"][1]["stamped"] = json!({ "nope": "now" }));
    assert_eq!(
        got,
        (
            "catalog-stamp-unknown-field",
            "kinds[1].stamped.nope".to_owned()
        )
    );
}

#[test]
fn two_parents_that_stamp_one_field_differently_are_refused_unless_the_child_says_it() {
    // kills: the first parent wins silently (a provenance choice nobody wrote down)
    let build = |own: Value| {
        let mut v = sample();
        v["kinds"][0]["stamped"] = json!({ "percent": "now" });
        let mut other = json!({ "kind": "other", "object": "Other" });
        other["fields"] = v["kinds"][0]["fields"].clone();
        other["stamped"] = json!({ "percent": "initiator" });
        v["kinds"].as_array_mut().unwrap().push(other);
        let mut child = json!({ "kind": "both", "object": "Both", "extends": ["Task", "Other"] });
        child["fields"] = v["kinds"][0]["fields"].clone();
        for (key, value) in own.as_object().unwrap() {
            child[key] = value.clone();
        }
        v["kinds"].as_array_mut().unwrap().push(child);
        v
    };
    let v = build(json!({}));
    let index = v["kinds"].as_array().unwrap().len() - 1;
    let got = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
    assert_eq!(
        (got.code, got.path),
        (
            "catalog-stamp-parents-disagree",
            format!("kinds[{index}].stamped.percent")
        )
    );
    // a third word (a new source) is refused: the same downgrade as a changed word
    let third =
        build(json!({ "stamped": { "percent": { "sequence": { "within": "progress" } } } }));
    let index = third["kinds"].as_array().unwrap().len() - 1;
    let got = ModuleCatalog::parse(&third.to_string()).expect_err("refused");
    assert_eq!(
        (got.code, got.path),
        (
            "catalog-stamp-source-changed",
            format!("kinds[{index}].stamped.percent")
        )
    );
    // the child names its own stamp with the word of one parent: that settles it
    for word in ["now", "initiator"] {
        let ok = build(json!({ "stamped": { "percent": word } }));
        let catalog = ModuleCatalog::parse(&ok.to_string()).unwrap();
        let child = catalog.kinds.last().unwrap();
        assert_eq!(child.stamped().next().map(|(_, s)| s.word()), Some(word));
    }
}
