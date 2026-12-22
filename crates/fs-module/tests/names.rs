//! Reference by name (RN-1): `kinds[].names`, `kinds[].object` and the kit row `check_kind_names`. The value `Named` is
//! tested where it lives (`fs-kernel-interfaces/tests/module_named.rs`, `non_exhaustive.rs`).
//!
//! Pattern: none (test).

use fs_kernel_interfaces::object::KindKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::cell::RefCell;

use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_module::{DeclaredKind, check_kind_names, check_sets, read_kinds};
use fs_kernel_types::{BasicType, FieldDescription};

fn kk(text: &str) -> KindKey {
    KindKey::parse(text).expect("a kind key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn one(more: &str) -> String {
    format!(r#"{{ "kinds": [{{ "kind": "person"{more} }}] }}"#)
}

/// A kind `person` in `records`, of the type `Person`, named by `field`.
fn kind(field: &str) -> DeclaredKind {
    DeclaredKind::new(kk("person"))
        .with_set("records", 1)
        .for_object(kn("Person"))
        .named_by(field)
}

fn field_of(object: &str, field: &str) -> Option<FieldDescription> {
    let basic = match field {
        "title" => BasicType::Text,
        "name" => BasicType::Name,
        "boss" => BasicType::Reference,
        "mail" => BasicType::Email,
        "state" => BasicType::Choice,
        "age" => BasicType::Integer,
        "note" => BasicType::MultilineText,
        "key" => BasicType::Key,
        "titles" => return Some(FieldDescription::new(field, BasicType::Text).multiple()),
        "mails" => return Some(FieldDescription::new(field, BasicType::Email).multiple()),
        _ => return None,
    };
    (object == "Person").then(|| FieldDescription::new(field, basic))
}

fn codes(kinds: &[DeclaredKind]) -> Vec<String> {
    check_kind_names(kinds, field_of)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn names_and_object_are_read_and_may_be_missing() {
    let read = read_kinds(&one(r#", "names": "title", "object": "Person""#)).unwrap();
    assert_eq!(read[0].names.as_deref(), Some("title"));
    assert_eq!(
        read[0].object.as_ref().map(CheckedName::as_str),
        Some("Person")
    );
    let old = read_kinds(&one("")).unwrap();
    assert_eq!((&old[0].names, &old[0].object), (&None, &None));
    let only_object = read_kinds(&one(r#", "object": "Person""#)).unwrap();
    assert_eq!(only_object[0].names, None);
    assert_eq!(
        only_object[0].object.as_ref().map(CheckedName::as_str),
        Some("Person")
    );
}

#[test]
fn names_or_object_of_another_type_refuses_the_file() {
    for key in ["names", "object"] {
        for value in ["1", "true", "null", "[\"a\"]", "{}"] {
            let text = one(&format!(r#", "{key}": {value}"#));
            let refused = read_kinds(&text).expect_err(&text).to_string();
            assert!(refused.contains(&format!("`{key}`")), "{refused}");
        }
    }
}

#[test]
fn rule_23_does_not_look_at_names_or_object() {
    let sets = FunctionSets::shipped();
    let bare = DeclaredKind::new(kk("person")).with_set("records", 1);
    let said = bare.clone().for_object(kn("Person")).named_by("title");
    let without = check_sets(&[bare], &[], &sets);
    assert_ne!(without, []);
    assert_eq!(check_sets(&[said], &[], &sets), without);
}

#[test]
fn the_builders_set_their_field_and_keep_the_rest() {
    let before = DeclaredKind::new(kk("person"))
        .with_set("records", 1)
        .without("search", "r");
    let after = before.clone().named_by("title").for_object(kn("Person"));
    assert_eq!(after.names.as_deref(), Some("title"));
    assert_eq!(
        after.object.as_ref().map(CheckedName::as_str),
        Some("Person")
    );
    assert_eq!(after.kind, before.kind);
    assert_eq!(after.sets, before.sets);
    assert_eq!(after.absent, before.absent);
}

#[test]
fn a_kind_without_names_is_green_and_nothing_is_asked() {
    let silent = DeclaredKind::new(kk("person"));
    let found = check_kind_names(&[silent], |_, _| panic!("asked"));
    assert_eq!(found, []);
}

#[test]
fn a_single_text_or_name_field_is_green() {
    assert_eq!(codes(&[kind("title"), kind("name")]), Vec::<String>::new());
}

#[test]
fn an_unknown_field_and_an_empty_word_are_red() {
    assert_eq!(codes(&[kind("nick")]), ["names-field-unknown: person.nick"]);
    let anything = |_: &str, f: &str| Some(FieldDescription::new(f, BasicType::Text));
    let found = check_kind_names(&[kind("")], anything);
    assert_eq!(found[0].to_string(), "names-field-unknown: person.");
    assert_eq!(found.len(), 1);
}

#[test]
fn another_basic_type_is_not_a_name_and_that_is_said_before_repeats() {
    for field in ["boss", "mail", "state", "age", "note", "key", "mails"] {
        assert_eq!(
            codes(&[kind(field)]),
            [format!("names-field-not-text: person.{field}")]
        );
    }
}

#[test]
fn a_repeating_text_field_does_not_say_which_value_is_the_name() {
    assert_eq!(
        codes(&[kind("titles")]),
        ["names-field-repeats: person.titles"]
    );
}

#[test]
fn the_type_is_asked_by_object_never_by_kind_and_each_kind_has_its_own_fault() {
    let asked = RefCell::new(Vec::new());
    let group = DeclaredKind::new(kk("group"))
        .with_set("records", 1)
        .for_object(kn("Group"))
        .named_by("label");
    let found = check_kind_names(&[kind("nick"), group], |object, field| {
        asked.borrow_mut().push(format!("{object}.{field}"));
        None
    });
    assert_eq!(asked.into_inner(), ["Person.nick", "Group.label"]);
    let about: Vec<&str> = found.iter().map(|f| f.about.as_str()).collect();
    assert_eq!(about, ["person.nick", "group.label"]);
}

#[test]
fn names_without_a_type_is_red_and_nothing_is_asked() {
    let none = DeclaredKind::new(kk("person"))
        .with_set("records", 1)
        .named_by("title");
    let found = check_kind_names(&[none], |_, _| panic!("asked"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].to_string(), "names-without-object: person");
}

#[test]
fn records_read_may_be_joined_directly_or_through_a_set_that_includes_it() {
    for set in ["records.read", "records", "records.trash"] {
        let k = DeclaredKind::new(kk("person"))
            .with_set(set, 1)
            .for_object(kn("Person"))
            .named_by("title");
        assert_eq!(codes(&[k]), Vec::<String>::new(), "{set}");
    }
}

#[test]
fn a_name_nobody_can_read_is_red() {
    let bare = DeclaredKind::new(kk("person"))
        .for_object(kn("Person"))
        .named_by("title");
    // `values` has a `get` of its own, but it is not the read of records.
    for k in [
        bare.clone(),
        bare.clone().with_set("values", 1),
        bare.with_set("members", 1),
        kind("title").without("get", "person.absent.get"),
    ] {
        assert_eq!(codes(&[k]), ["names-not-readable: person.title"]);
    }
    let searchless = kind("title").without("search", "r");
    assert_eq!(codes(&[searchless]), Vec::<String>::new());
}

#[test]
fn an_unreadable_name_does_not_hide_the_other_fault() {
    let k = DeclaredKind::new(kk("person"))
        .for_object(kn("Person"))
        .named_by("mail");
    assert_eq!(
        codes(&[k]),
        [
            "names-not-readable: person.mail",
            "names-field-not-text: person.mail"
        ]
    );
    let untyped = DeclaredKind::new(kk("person")).named_by("title");
    assert_eq!(
        codes(&[untyped]),
        [
            "names-not-readable: person.title",
            "names-without-object: person"
        ]
    );
}

#[test]
fn an_object_that_is_no_kind_name_refuses_the_file_and_is_not_repeated() {
    for word in ["", "no kind"] {
        let text = format!(r#"{{ "kinds": [{{ "kind": "person", "object": "{word}" }}] }}"#);
        let no = read_kinds(&text).expect_err("no kind name").to_string();
        assert_eq!(
            no,
            "commands.json has the wrong shape: person: `object` is no kind name"
        );
    }
}
