//! Kit rows of `FormEntry` and of the read word `ModuleRead::forms`: the default is empty, and an entry is checked once.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::fake::OwnerOnlyModule;
use fs_kernel_interfaces::module::{
    FieldBasic, FormEntry, ModuleRead, RawField, RawFormEntry, RawFormMap,
};
use fs_kernel_types::BasicType;

fn sample() -> RawFormEntry {
    RawFormEntry {
        name: "rows".into(),
        version: "1.0.0".into(),
        type_word: "Stream".into(),
        fields: vec![
            RawField::new("name", "text"),
            RawField::new("percentComplete", "number"),
            RawField::new("when", "date-time"),
            RawField::new("weight", "measure").with_dimension("mass"),
            RawField::new("length", "measure"),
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
    assert_eq!(entry.fields().len(), 5);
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
        problem(|r| r.fields[0].name = "a b".into()),
        "form-entry-bad-field-name"
    );
    for w in ["", "unknown", "Text", "money", "Measure"] {
        assert_eq!(
            problem(|r| r.fields[0].basic = w.into()),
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
        problem(|raw| raw.fields.push(RawField::new("name", "text"))),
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

#[test]
fn a_dimension_is_valid_only_on_measure() {
    let entry = FormEntry::parse(&sample()).expect("sample");
    let weight = &entry.fields()[3].1;
    assert_eq!(weight.basic(), FieldBasic::Measure);
    assert_eq!(
        weight.dimension().map(ToString::to_string).as_deref(),
        Some("mass")
    );
    assert!(
        entry.fields()[4].1.dimension().is_none(),
        "unset = a free unit"
    );
    assert_eq!(
        problem(|r| r.fields[0].dimension = Some("mass".into())),
        "form-entry-dimension-not-measure"
    );
    assert_eq!(
        problem(|r| r.fields[1].dimension = Some("mass".into())),
        "form-entry-dimension-not-measure"
    );
    for bad in ["", "Mass", "a b", "mass-"] {
        assert_eq!(
            problem(|r| r.fields[3].dimension = Some(bad.into())),
            "form-entry-bad-dimension",
            "{bad:?}"
        );
    }
}

#[test]
fn the_basic_table_is_total_and_round_trips() {
    for (basic, word, basic_type) in FieldBasic::TABLE {
        assert_eq!(basic.word(), word);
        assert_eq!(basic.basic_type(), basic_type);
        assert_eq!(FieldBasic::from_word(word), Some(basic));
        assert_eq!(FieldBasic::from_basic_type(basic_type), Some(basic));
    }
    let words: std::collections::BTreeSet<_> = FieldBasic::TABLE.iter().map(|r| r.1).collect();
    assert_eq!(words.len(), FieldBasic::TABLE.len(), "no word twice");
    let types: Vec<_> = FieldBasic::TABLE.iter().map(|r| r.2).collect();
    for (i, t) in types.iter().enumerate() {
        assert!(!types[i + 1..].contains(t), "no basic type twice: {t:?}");
    }
    assert_eq!(FieldBasic::from_basic_type(BasicType::Unknown), None);
    assert_eq!(FieldBasic::from_basic_type(BasicType::Line), None);
}

#[test]
fn the_basic_table_pairs_are_the_decided_ones() {
    let pairs = [
        ("text", BasicType::Text),
        ("email", BasicType::Email),
        ("phone", BasicType::Phone),
        ("number", BasicType::Integer),
        ("bool", BasicType::Flag),
        ("date", BasicType::Date),
        ("date-time", BasicType::DateTime),
        ("choice", BasicType::Choice),
        ("reference", BasicType::Reference),
        ("keywords", BasicType::Keywords),
        ("link", BasicType::Link),
        ("image", BasicType::Image),
        ("multilineText", BasicType::MultilineText),
        ("whole", BasicType::Whole),
        ("duration", BasicType::Duration),
        ("measure", BasicType::Measure),
    ];
    assert_eq!(pairs.len(), FieldBasic::TABLE.len());
    for (word, basic_type) in pairs {
        let basic = FieldBasic::from_word(word).expect(word);
        assert_eq!(basic.basic_type(), basic_type, "{word}");
    }
}
