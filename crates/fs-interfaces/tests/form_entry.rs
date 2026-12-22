//! Kit rows of `FormEntry` and of the read word `ModuleRead::forms`: the default is empty, and an entry is checked once.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::fake::OwnerOnlyModule;
use fs_kernel_interfaces::module::{FormEntry, ModuleRead, RawFormEntry, RawFormMap};

fn sample() -> RawFormEntry {
    RawFormEntry {
        name: "rows".into(),
        version: "1.0.0".into(),
        type_word: "Stream".into(),
        fields: vec![
            ("name".into(), "text".into()),
            ("percentComplete".into(), "number".into()),
            ("when".into(), "date-time".into()),
        ],
        map: Some(RawFormMap {
            items: "Stream".into(),
            label: "name".into(),
            columns: vec!["percentComplete".into()],
        }),
    }
}

fn problem(change: impl FnOnce(&mut RawFormEntry)) -> &'static str {
    let mut raw = sample();
    change(&mut raw);
    FormEntry::parse(&raw).expect_err("refused").code
}

#[test]
fn a_module_without_the_word_answers_an_empty_list() {
    assert_eq!(OwnerOnlyModule::new().forms().len(), 0);
}

#[test]
fn a_sample_entry_round_trips() {
    let entry = FormEntry::parse(&sample()).expect("sample");
    assert_eq!(entry.to_raw(), sample());
    assert_eq!(entry.name().to_string(), "rows");
    assert_eq!(entry.fields().len(), 3);
    assert_eq!(entry.map().expect("map").columns().len(), 1);
    let mut no_map = sample();
    no_map.map = None;
    let entry = FormEntry::parse(&no_map).expect("no map");
    assert!(entry.map().is_none() && entry.to_raw() == no_map);
}

#[test]
fn parse_refuses_what_is_no_entry() {
    assert_eq!(problem(|r| r.name.clear()), "form-entry-bad-name");
    assert_eq!(problem(|r| r.name = "1rows".into()), "form-entry-bad-name");
    for v in ["", "1.0", "1.0.0-rc1", "x"] {
        assert_eq!(
            problem(|r| r.version = v.into()),
            "form-entry-bad-version",
            "{v}"
        );
    }
    assert_eq!(problem(|r| r.type_word.clear()), "form-entry-bad-type");
    assert_eq!(
        problem(|r| r.fields[0].0 = "a b".into()),
        "form-entry-bad-field-name"
    );
    for w in ["", "unknown", "Text", "money"] {
        assert_eq!(
            problem(|r| r.fields[0].1 = w.into()),
            "form-entry-unknown-field-word",
            "{w}"
        );
    }
    assert_eq!(
        problem(|r| r.map.as_mut().expect("map").label.clear()),
        "form-entry-bad-map"
    );
    assert_eq!(
        problem(|r| r.map.as_mut().expect("map").columns.push("a b".into())),
        "form-entry-bad-map"
    );
}

#[test]
fn parse_refuses_a_field_name_twice() {
    assert_eq!(
        problem(|raw| raw.fields.push(("name".into(), "text".into()))),
        "form-entry-duplicate-field"
    );
}

#[test]
fn parse_refuses_a_map_that_names_no_field_of_the_entry() {
    assert_eq!(
        problem(|raw| raw.map.as_mut().expect("map").label = "missing".into()),
        "form-entry-map-field-unknown"
    );
    assert_eq!(
        problem(|raw| raw
            .map
            .as_mut()
            .expect("map")
            .columns
            .push("nowhere".into())),
        "form-entry-map-field-unknown"
    );
}
