//! The kit rows of the typed reader: one refusal per rule, each with its CODE and the PATH of the field, never the value.
//!
//! Pattern: Specification (one case per promise).

use fs_kernel_module::{CatalogProblem, CatalogVersion, ModuleCatalog};
use serde_json::Value;

const SAMPLE: &str = include_str!("data/catalog-sample.json");

/// The sample with `edit` applied, refused: the code and the path.
fn refused(edit: impl Fn(&mut Value)) -> (&'static str, String) {
    let mut sample: Value = serde_json::from_str(SAMPLE).unwrap();
    edit(&mut sample);
    let said = ModuleCatalog::parse(&sample.to_string()).expect_err("refused");
    (said.code, said.path)
}

#[test]
fn the_sample_itself_is_valid() {
    assert!(ModuleCatalog::parse(SAMPLE).is_ok());
    assert_eq!(CatalogVersion::current().to_string(), "1.0.0");
}

#[test]
fn an_unknown_key_is_refused_at_every_level() {
    for (at, path) in [
        ("", "future"),
        ("/commands/0", "commands[0].future"),
        ("/commands/0/params/3", "commands[0].params[3].future"),
        (
            "/commands/0/params/3/source",
            "commands[0].params[3].source.future",
        ),
        (
            "/commands/0/params/3/choices/0",
            "commands[0].params[3].choices[0].future",
        ),
        ("/commands/0/help", "commands[0].help.future"),
        ("/commands/0/blob", "commands[0].blob.future"),
        ("/kinds/0", "kinds[0].future"),
        ("/kinds/0/fields/0", "kinds[0].fields[0].future"),
        ("/kinds/0/sets/0", "kinds[0].sets[0].future"),
        ("/kinds/0/absent/0", "kinds[0].absent[0].future"),
        ("/kinds/0/rules/0", "kinds[0].rules[0].future"),
        ("/kinds/0/old_keys/0", "kinds[0].old_keys[0].future"),
        ("/kinds/0/words/0", "kinds[0].words[0].future"),
        ("/requires/0", "requires[0].future"),
        ("/parents/0", "parents[0].future"),
        ("/vault", "vault.future"),
        ("/sees_limits", "sees_limits.future"),
        ("/kinds/0/sees", "kinds[0].sees.future"),
        ("/projections/agenda", "projections.agenda.future"),
        (
            "/projections/agenda/kinds/0",
            "projections.agenda.kinds[0].future",
        ),
    ] {
        let got = refused(|v| {
            v.pointer_mut(if at.is_empty() { "" } else { at }).unwrap()["future"] = 1.into();
        });
        assert_eq!(got, ("catalog-unknown-key", path.to_owned()), "{at}");
    }
}

#[test]
fn both_caller_limits_are_a_refusal_and_one_is_not() {
    let got = refused(|v| {
        v["commands"][0]["seat_only"] = true.into();
    });
    assert_eq!(got, ("catalog-both-limits", "commands[0]".to_owned()));
    let mut ok: Value = serde_json::from_str(SAMPLE).unwrap();
    ok["commands"][0]["human_only"] = false.into();
    ok["commands"][0]["seat_only"] = true.into();
    assert!(ModuleCatalog::parse(&ok.to_string()).is_ok());
}

#[test]
fn a_bad_forms_reference_is_refused_with_its_place() {
    for bad in [
        "rows",
        "rows@1.0",
        "rows@1.0.0.0",
        "rows@01.0.0",
        "Rows Of@1.0.0",
        "@1.0.0",
        "rows@x.y.z",
        "rows@1.0.0-rc",
    ] {
        let got = refused(|v| v["kinds"][0]["forms"][1] = bad.into());
        assert_eq!(
            got,
            ("catalog-bad-forms-ref", "kinds[0].forms[1]".to_owned()),
            "{bad}"
        );
    }
    let twice = refused(|v| v["kinds"][0]["forms"][1] = "rows@2.0.0".into());
    assert_eq!(twice.0, "catalog-bad-forms-ref");
    let no_text = refused(|v| v["kinds"][0]["forms"][0] = 5.into());
    assert_eq!(no_text.0, "catalog-bad-forms-ref");
}

#[test]
fn the_old_inline_help_is_refused_and_a_name_is_not() {
    let got = refused(|v| {
        v["commands"][0]["help"] = serde_json::json!({ "text": { "en": "Create it.", "de": "Lege es an." }, "topic": "x" });
    });
    assert_eq!(
        got,
        (
            "catalog-old-inline-help",
            "commands[0].help.text".to_owned()
        )
    );
    let no_text = refused(|v| v["commands"][0]["help"] = serde_json::json!({ "topic": "x" }));
    assert_eq!(no_text.0, "catalog-missing-key");
    let plain = refused(|v| v["commands"][0]["help"] = "task.help".into());
    assert_eq!(plain.0, "catalog-not-object");
}

#[test]
fn an_unknown_catalog_version_is_refused_before_anything_else() {
    for version in ["2.0.0", "0.9.9", "1.0.1"] {
        // also with a key this reader does not know: the VERSION is what is said
        let got = refused(|v| {
            v["catalog_version"] = version.into();
            v["future"] = 1.into();
        });
        assert_eq!(
            got,
            ("catalog-version-unknown", "catalog_version".to_owned()),
            "{version}"
        );
    }
    for bad in ["1.0", "one", "1.0.0-rc1", ""] {
        assert_eq!(
            refused(|v| v["catalog_version"] = bad.into()).0,
            "catalog-bad-value",
            "{bad}"
        );
    }
    assert_eq!(
        refused(|v| v["catalog_version"] = 1.into()).0,
        "catalog-wrong-type"
    );
}

#[test]
fn a_missing_required_key_is_refused_with_its_path() {
    for (parent, key, path) in [
        ("", "catalog_version", "catalog_version"),
        ("", "module", "module"),
        ("", "contract", "contract"),
        ("", "contract_version", "contract_version"),
        ("", "commands", "commands"),
        ("/commands/0", "capability", "commands[0].capability"),
        ("/commands/0", "object", "commands[0].object"),
        ("/commands/0", "activity", "commands[0].activity"),
        ("/commands/0/params/0", "path", "commands[0].params[0].path"),
        ("/kinds/0", "kind", "kinds[0].kind"),
        ("/kinds/0/fields/0", "basic", "kinds[0].fields[0].basic"),
        ("/kinds/0/fields/0", "label", "kinds[0].fields[0].label"),
        ("/kinds/0/sets/0", "version", "kinds[0].sets[0].version"),
        ("/requires/0", "required", "requires[0].required"),
    ] {
        let got = refused(|v| {
            let at = if parent.is_empty() {
                v
            } else {
                v.pointer_mut(parent).unwrap()
            };
            at.as_object_mut().unwrap().remove(key);
        });
        assert_eq!(got, ("catalog-missing-key", path.to_owned()), "{path}");
    }
}

#[test]
fn a_value_that_is_no_word_is_refused_without_repeating_it() {
    const SECRET: &str = "Secret Text";
    for (pointer, path) in [
        ("/module", "module"),
        ("/commands/0/capability", "commands[0].capability"),
        ("/commands/0/activity", "commands[0].activity"),
        ("/commands/0/help/text", "commands[0].help.text"),
        ("/kinds/0/kind", "kinds[0].kind"),
        ("/kinds/0/fields/0/name", "kinds[0].fields[0].name"),
        ("/kinds/0/ai_access", "kinds[0].ai_access"),
        ("/owner", "owner"),
        ("/host", "host"),
    ] {
        let mut sample: Value = serde_json::from_str(SAMPLE).unwrap();
        *sample.pointer_mut(pointer).unwrap() = SECRET.into();
        let said = ModuleCatalog::parse(&sample.to_string()).expect_err(pointer);
        assert_eq!(said.path, path);
        assert!(!said.to_string().contains(SECRET), "{said}");
    }
    let said = ModuleCatalog::parse("{ not json").unwrap_err();
    assert_eq!((said.code, said.path.as_str()), ("catalog-not-json", ""));
}

#[test]
fn a_measure_dimension_belongs_to_a_measure_only() {
    let got = refused(|v| {
        v["kinds"][0]["fields"][0]["dimension"] = "time".into();
    });
    assert_eq!(
        got,
        (
            "catalog-bad-value",
            "kinds[0].fields[0].dimension".to_owned()
        )
    );
}

#[test]
fn sees_and_projections_are_typed_so_a_misspelt_key_inside_them_is_refused() {
    let at = |edit: &dyn Fn(&mut Value)| refused(|v| edit(v));
    // a misspelt source word: no source at all
    let got = at(&|v| {
        v["kinds"][0]["sees"] = serde_json::json!({ "vai": "maintainer" });
    });
    assert_eq!(got, ("catalog-missing-key", "kinds[0].sees".to_owned()));
    // two sources in one object
    let got = at(&|v| {
        v["kinds"][0]["sees"] = serde_json::json!({ "via": "maintainer", "group": "g" });
    });
    assert_eq!(got, ("catalog-bad-value", "kinds[0].sees".to_owned()));
    // a flag source must be exactly true; a stay key only on `by`
    let got = at(&|v| {
        v["kinds"][0]["sees"] = serde_json::json!({ "owner": "yes" });
    });
    assert_eq!(got, ("catalog-bad-value", "kinds[0].sees.owner".to_owned()));
    let got = at(&|v| {
        v["kinds"][0]["sees"] = serde_json::json!({ "via": "maintainer", "of": "x" });
    });
    assert_eq!(got, ("catalog-bad-value", "kinds[0].sees.of".to_owned()));
    // inside a list, with the index
    let got = at(&|v| {
        v["kinds"][0]["sees"] =
            serde_json::json!([{ "via": "maintainer" }, { "owner": true, "futur": 1 }]);
    });
    assert_eq!(
        got,
        ("catalog-unknown-key", "kinds[0].sees[1].futur".to_owned())
    );
    let got = at(&|v| {
        v["kinds"][0]["sees"] = serde_json::json!([]);
    });
    assert_eq!(got.0, "catalog-bad-value");
    // projections: a misspelt `word`, no kinds, a bad field name
    let got = at(&|v| {
        v["projections"]["agenda"] =
            serde_json::json!({ "word": ["list"], "kinds": [{ "kind": "tasks" }] });
    });
    assert_eq!(
        got,
        ("catalog-missing-key", "projections.agenda.words".to_owned())
    );
    let got = at(&|v| {
        v["projections"]["agenda"]["word"] = serde_json::json!(["list"]);
    });
    assert_eq!(
        got,
        ("catalog-unknown-key", "projections.agenda.word".to_owned())
    );
    let got = at(&|v| {
        v["projections"]["agenda"]["kinds"] = serde_json::json!([]);
    });
    assert_eq!(
        got,
        ("catalog-bad-value", "projections.agenda.kinds".to_owned())
    );
    let got = at(&|v| {
        v["projections"]["agenda"]["kinds"][0]["fields"] = serde_json::json!(["Not A Field"]);
    });
    assert_eq!(got.0, "catalog-bad-value");
    let got = at(&|v| {
        v["projections"] = serde_json::json!([]);
    });
    assert_eq!(got, ("catalog-wrong-type", "projections".to_owned()));
}

#[test]
fn a_problem_names_the_first_segment_of_its_path() {
    let at = |path: &str| CatalogProblem {
        code: "catalog-unknown-key",
        path: path.to_owned(),
    };
    assert_eq!(at("commands[2].params[0].min").field(), "commands");
    assert_eq!(at("catalog_version").field(), "catalog_version");
    assert_eq!(at("kinds[0]").field(), "kinds");
    assert_eq!(at("").field(), "");
}
