//! The `stamped` and `append_only` keys of a kind: parsed, written back, inherited, and every misspelling still refused.
//!
//! Pattern: Specification (one case per promise; each row names the mutants it kills).

use fs_kernel_interfaces::object::CheckedName;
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
