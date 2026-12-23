//! Move 8, row 16: the origin of a change is `fs_kernel_types::ChangeOrigin`; a part that is not one clean line is an error, never a quiet
//! `untold`, and an origin that says nothing is `untold` (there is no `Default`).

use fs_kernel_interfaces::module::{ChangeKind, ChangeRef};
use fs_kernel_types::{BasicValue as _, ChangeOrigin, Reference, Utc};

#[test]
fn an_unclean_part_is_an_error_and_never_untold() {
    for (program, instance, device) in [("a\nb", "", ""), ("", "x\ry", ""), ("", "", "d\u{0}")] {
        assert!(
            ChangeOrigin::new(None, program, instance, device).is_err(),
            "{program:?} {instance:?} {device:?}"
        );
    }
}

#[test]
fn an_origin_that_says_nothing_is_untold() {
    let said_nothing = ChangeOrigin::new(None, "", "", "").expect("empty parts are allowed");
    assert_eq!(said_nothing, ChangeOrigin::untold());
    assert!(ChangeOrigin::untold().is_untold());
    assert_eq!(ChangeOrigin::untold().person(), None);
}

#[test]
fn the_change_keeps_the_origin_it_was_made_with() {
    let person = Reference::parse("urn:uuid:1").expect("a person");
    let origin =
        ChangeOrigin::new(Some(person.clone()), "net.example.prog", "i1", "").expect("an origin");
    let change = ChangeRef::new(
        "a-1",
        "note-1",
        "2",
        "1",
        origin.clone(),
        ChangeKind::Update,
        Utc::from_millis(5),
    );
    assert_eq!(change.origin, origin);
    assert_eq!(change.origin.person(), Some(&person));
    assert_eq!(change.origin.program(), Some("net.example.prog"));
    assert_eq!(change.origin.device(), None);
}
