//! CV-2: `DeclaredKind::value_kind` and the kit row `check_kind_objects`.
//!
//! Pattern: none (test).

use fs_kernel_module::{DeclaredKind, check_kind_objects};
use fs_kernel_types::{
    BasicType, CheckedName, FieldDescription, KindKey, KindName, TypeDescription, TypeRegistry,
};

fn shipped() -> TypeRegistry {
    let mut types = TypeRegistry::new();
    let person = TypeDescription::new("Person", "people", "RFC 9553", "person")
        .field(FieldDescription::new("title", BasicType::Text).label("person-title"));
    types.add(person).unwrap();
    types
}

fn person() -> KindKey {
    KindKey::parse("person").expect("a kind key")
}

/// The kind with the declared object; `None` when the word cannot even be a kind name (refused at the edge).
fn of(object: &str) -> Option<DeclaredKind> {
    KindName::parse(object)
        .ok()
        .map(|name| DeclaredKind::new(person()).for_object(name))
}

fn good(object: &str) -> DeclaredKind {
    of(object).expect("a kind name")
}

fn codes(kinds: &[DeclaredKind]) -> Vec<String> {
    check_kind_objects(kinds, &shipped())
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_value_kind_is_the_declared_object() {
    let name = good("Person").value_kind().unwrap().unwrap();
    assert_eq!(name.as_str(), "Person");
    assert!(name.as_whole().is_some());
    assert_eq!(DeclaredKind::new(person()).value_kind(), Ok(None));
    for bad in ["", "person", "email", "A b"] {
        assert!(
            of(bad).is_none_or(|kind| kind.value_kind().is_err()),
            "{bad:?}"
        );
    }
}

#[test]
fn a_declared_object_needs_a_shipped_type_description() {
    let note = DeclaredKind::new(KindKey::parse("note").expect("a kind key"));
    assert_eq!(codes(&[good("Person"), note]), [""; 0]);
    assert_eq!(
        codes(&[good("Group")]),
        ["object-undescribed: person.Group"]
    );
    // A word that is no kind name at all never reaches the declaration: it is refused at the edge.
    for bad in ["email", ""] {
        if let Some(kind) = of(bad) {
            assert_eq!(codes(&[kind]), [format!("object-name-bad: person.{bad}")]);
        }
    }
}
