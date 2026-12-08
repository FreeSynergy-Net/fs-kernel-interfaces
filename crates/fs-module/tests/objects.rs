//! CV-2: `DeclaredKind::value_kind` and the kit row `check_kind_objects`.
//!
//! Pattern: none (test).

use fs_module::{DeclaredKind, check_kind_objects};
use fs_types::{BasicType, CheckedName, FieldDescription, TypeDescription, TypeRegistry};

fn shipped() -> TypeRegistry {
    let mut types = TypeRegistry::new();
    let person = TypeDescription::new("Person", "people", "RFC 9553", "person")
        .field(FieldDescription::new("title", BasicType::Text).label("person-title"));
    types.add(person).unwrap();
    types
}

fn of(object: &str) -> DeclaredKind {
    DeclaredKind::new("person").for_object(object)
}

fn codes(kinds: &[DeclaredKind]) -> Vec<String> {
    check_kind_objects(kinds, &shipped())
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_value_kind_is_the_declared_object() {
    let name = of("Person").value_kind().unwrap().unwrap();
    assert_eq!(name.as_str(), "Person");
    assert!(name.as_whole().is_some());
    assert_eq!(DeclaredKind::new("person").value_kind(), Ok(None));
    for bad in ["", "person", "email", "A b"] {
        assert!(of(bad).value_kind().is_err(), "{bad:?}");
    }
}

#[test]
fn a_declared_object_needs_a_shipped_type_description() {
    assert_eq!(codes(&[of("Person"), DeclaredKind::new("note")]), [""; 0]);
    assert_eq!(codes(&[of("Group")]), ["object-undescribed: person.Group"]);
    assert_eq!(codes(&[of("email")]), ["object-name-bad: person.email"]);
    assert_eq!(codes(&[of("")]), ["object-name-bad: person."]);
}
