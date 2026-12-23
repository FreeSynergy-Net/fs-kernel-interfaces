//! The three floor keys the object host enforces (`max_parts`, `secret`, `sees_limits`): checked counts and flags, one refusal row each.
//!
//! Pattern: Specification (one case per promise).

use fs_kernel_module::ModuleCatalog;
use serde_json::Value;

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn refused(edit: impl Fn(&mut Value)) -> (&'static str, String) {
    let mut sample: Value = serde_json::from_str(SAMPLE).unwrap();
    edit(&mut sample);
    let said = ModuleCatalog::parse(&sample.to_string()).expect_err("refused");
    (said.code, said.path)
}

#[test]
fn the_floor_keys_are_checked_counts_and_flags() {
    for bad in [
        serde_json::json!(0),
        serde_json::json!(-1),
        serde_json::json!(1.5),
        serde_json::json!(4_294_967_296_u64),
    ] {
        let got = refused(|v| v["sees_limits"]["hops"] = bad.clone());
        assert_eq!(
            got,
            ("catalog-bad-value", "sees_limits.hops".to_owned()),
            "{bad}"
        );
        let got = refused(|v| v["sees_limits"]["scan"] = bad.clone());
        assert_eq!(
            got,
            ("catalog-bad-value", "sees_limits.scan".to_owned()),
            "{bad}"
        );
        let got = refused(|v| v["kinds"][0]["fields"][0]["max_parts"] = bad.clone());
        assert_eq!(
            got,
            (
                "catalog-bad-value",
                "kinds[0].fields[0].max_parts".to_owned()
            ),
            "{bad}"
        );
    }
    let got = refused(|v| v["sees_limits"]["hops"] = "3".into());
    assert_eq!(got.0, "catalog-wrong-type");
    let got = refused(|v| v["sees_limits"] = serde_json::json!([3]));
    assert_eq!(got.0, "catalog-not-object");
    let got = refused(|v| v["kinds"][0]["fields"][0]["secret"] = "yes".into());
    assert_eq!(
        got,
        ("catalog-wrong-type", "kinds[0].fields[0].secret".to_owned())
    );
    // one limit alone, and none, are valid
    let mut ok: Value = serde_json::from_str(SAMPLE).unwrap();
    ok["sees_limits"] = serde_json::json!({ "scan": 9 });
    assert!(ModuleCatalog::parse(&ok.to_string()).is_ok());
    ok["sees_limits"] = serde_json::json!({});
    assert!(ModuleCatalog::parse(&ok.to_string()).is_ok());
}

#[test]
fn ai_access_defaults_to_no_and_the_writer_always_says_it() {
    use fs_kernel_module::AiAccess;
    let mut sample: Value = serde_json::from_str(SAMPLE).unwrap();
    sample["kinds"][1]
        .as_object_mut()
        .unwrap()
        .remove("ai_access");
    let read = ModuleCatalog::parse(&sample.to_string()).unwrap();
    assert_eq!(
        read.kinds[1].ai_access,
        AiAccess::No,
        "a missing key reads No"
    );
    assert_eq!(
        read.to_value()["kinds"][1]["ai_access"],
        "no",
        "the writer says it"
    );
    for (word, want) in [
        ("no", AiAccess::No),
        ("read", AiAccess::Read),
        ("write", AiAccess::Write),
    ] {
        sample["kinds"][1]["ai_access"] = word.into();
        let c = ModuleCatalog::parse(&sample.to_string()).unwrap();
        assert_eq!(c.kinds[1].ai_access, want);
        assert_eq!(c.to_value()["kinds"][1]["ai_access"], word);
    }
    let got = refused(|v| v["kinds"][1]["ai_access"] = "admin".into());
    assert_eq!(got, ("catalog-bad-value", "kinds[1].ai_access".to_owned()));
}

#[test]
fn the_text_ceilings_of_a_field_are_checked_counts() {
    for key in ["max_languages", "max_value_bytes", "max_total_bytes"] {
        for bad in [
            serde_json::json!(0),
            serde_json::json!(-1),
            serde_json::json!(2.5),
            serde_json::json!(4_294_967_296_u64),
        ] {
            let got = refused(|v| v["kinds"][0]["fields"][0][key] = bad.clone());
            assert_eq!(
                got,
                ("catalog-bad-value", format!("kinds[0].fields[0].{key}")),
                "{key} {bad}"
            );
        }
        let got = refused(|v| v["kinds"][0]["fields"][0][key] = "3".into());
        assert_eq!(
            got,
            ("catalog-wrong-type", format!("kinds[0].fields[0].{key}")),
            "{key}"
        );
    }
}
