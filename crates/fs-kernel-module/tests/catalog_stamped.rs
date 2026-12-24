//! The `stamped` and `append_only` keys of a kind: parsed, written back, inherited, and every misspelling still refused.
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
fn both_keys_parse_and_round_trip() {
    let mut v = sample();
    v["kinds"][0]["stamped"] = json!({
        "percent": "now",
        "progress": "initiator",
        "outcome": { "sequence": { "within": "parent" } },
    });
    v["kinds"][0]["append_only"] = true.into();
    let catalog = ModuleCatalog::parse(&v.to_string()).unwrap();
    let kind = &catalog.kinds[0];
    assert!(kind.append_only());
    let got: Vec<(&str, &str, Option<&str>)> = kind
        .stamped()
        .map(|(f, s)| (f.as_str(), s.word(), s.within()))
        .collect();
    assert_eq!(
        got,
        [
            ("outcome", "sequence", Some("parent")),
            ("percent", "now", None),
            ("progress", "initiator", None)
        ]
    );
    let again = ModuleCatalog::parse(&catalog.to_json()).unwrap();
    assert_eq!(again, catalog);
    assert_eq!(again.to_value()["kinds"][0]["stamped"]["percent"], "now");
    assert_eq!(again.to_value()["kinds"][0]["append_only"], true);
}

#[test]
fn absent_keys_mean_nothing_and_are_not_written() {
    let catalog = ModuleCatalog::parse(SAMPLE).unwrap();
    assert!(!catalog.kinds[0].append_only());
    assert_eq!(catalog.kinds[0].stamped().count(), 0);
    let out = catalog.to_value();
    assert!(out["kinds"][0].get("stamped").is_none());
    assert!(out["kinds"][0].get("append_only").is_none());
}

#[test]
fn a_typo_of_either_key_is_still_an_unknown_key() {
    for typo in [
        "stamp",
        "stamps",
        "Stamped",
        "appendonly",
        "append_only_",
        "append-only",
    ] {
        let got = refused(|v| v["kinds"][0][typo] = true.into());
        assert_eq!(
            got,
            ("catalog-unknown-key", format!("kinds[0].{typo}")),
            "{typo}"
        );
    }
    // a typo inside a source is refused with its path as well
    let got = refused(|v| {
        v["kinds"][0]["stamped"] =
            json!({ "percent": { "sequence": { "within": "parent", "x": 1 } } });
    });
    assert_eq!(
        got,
        (
            "catalog-unknown-key",
            "kinds[0].stamped.percent.sequence.x".to_owned()
        )
    );
    let got = refused(|v| {
        v["kinds"][0]["stamped"] =
            json!({ "percent": { "sequence": { "within": "parent" }, "seq": 1 } });
    });
    assert_eq!(
        got,
        (
            "catalog-unknown-key",
            "kinds[0].stamped.percent.seq".to_owned()
        )
    );
}

#[test]
fn a_stamp_on_an_unknown_field_is_refused() {
    let got = refused(|v| v["kinds"][0]["stamped"] = json!({ "nope": "now" }));
    assert_eq!(
        got,
        (
            "catalog-stamp-unknown-field",
            "kinds[0].stamped.nope".to_owned()
        )
    );
    // a field that is not `read_only` may be stamped: the host refuses a caller value for it
    let mut ok = sample();
    ok["kinds"][0]["stamped"] = json!({ "title": "now" });
    assert!(ModuleCatalog::parse(&ok.to_string()).is_ok());
}

#[test]
fn a_bad_source_is_refused_with_its_place() {
    for (source, code, path) in [
        (
            json!("later"),
            "catalog-bad-value",
            "kinds[0].stamped.percent",
        ),
        (
            json!("Now"),
            "catalog-bad-value",
            "kinds[0].stamped.percent",
        ),
        (
            json!("sequence"),
            "catalog-bad-value",
            "kinds[0].stamped.percent",
        ),
        (json!(5), "catalog-wrong-type", "kinds[0].stamped.percent"),
        (
            json!({}),
            "catalog-missing-key",
            "kinds[0].stamped.percent.sequence",
        ),
        (
            json!({ "sequence": {} }),
            "catalog-missing-key",
            "kinds[0].stamped.percent.sequence.within",
        ),
        (
            json!({ "sequence": { "within": "Not A Word" } }),
            "catalog-bad-value",
            "kinds[0].stamped.percent.sequence.within",
        ),
        (
            json!({ "sequence": "parent" }),
            "catalog-not-object",
            "kinds[0].stamped.percent.sequence",
        ),
    ] {
        let got = refused(|v| v["kinds"][0]["stamped"] = json!({ "percent": source.clone() }));
        assert_eq!(got, (code, path.to_owned()), "{source}");
    }
    let got = refused(|v| v["kinds"][0]["stamped"] = json!(["percent"]));
    assert_eq!(got, ("catalog-wrong-type", "kinds[0].stamped".to_owned()));
}

#[test]
fn append_only_takes_a_flag_and_nothing_else() {
    for bad in [json!("true"), json!(1), json!(null), json!([true])] {
        let got = refused(|v| v["kinds"][0]["append_only"] = bad.clone());
        assert_eq!(
            got,
            ("catalog-wrong-type", "kinds[0].append_only".to_owned()),
            "{bad}"
        );
    }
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
    let third = build(json!({ "stamped": { "percent": { "sequence": { "within": "progress" } } } }));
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
