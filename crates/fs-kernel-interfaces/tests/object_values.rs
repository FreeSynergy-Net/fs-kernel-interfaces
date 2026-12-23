//! The object model base contract (`fs_kernel_interfaces::object`): the values - trail, disclosure, command.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_kernel_interfaces::object::Keyed as _;

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_interfaces::object::{Command, Disclosure, Frame, Trail};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

// ---- trail ----

#[test]
fn trail_refuses_the_same_call_and_a_too_deep_one() {
    let trail = Trail::default()
        .enter(Frame::new("a", "1"), 3)
        .and_then(|t| t.enter(Frame::new("b", "1"), 3))
        .unwrap();
    assert_eq!(trail.frames().len(), 2);

    let same = trail.enter(Frame::new("a", "1"), 3).unwrap_err();
    assert_eq!(
        (same.kind().key(), same.status().code(), same.detail()),
        ("loop", 508, "same-call")
    );

    // The same workflow with another input is recursion, allowed up to the limit.
    let deeper = trail.enter(Frame::new("a", "2"), 3).unwrap();
    let deep = deeper.enter(Frame::new("a", "3"), 3).unwrap_err();
    assert_eq!((deep.kind().key(), deep.detail()), ("loop", "too-deep"));

    assert!(Trail::default().enter(Frame::new("a", "1"), 0).is_err());
    assert_eq!(Trail::from_frames(trail.frames().to_vec()), trail);
}

// ---- disclosure ----

#[test]
fn disclosure_gives_only_what_both_allow() {
    let owner = Disclosure::only(["name", "email"]);
    let form = Disclosure::only(["name", "phone"]);
    let given = owner.meet(&form);
    assert!(given.shows("name"));
    assert!(!given.shows("email") && !given.shows("phone"));
    assert_eq!(given, form.meet(&owner));

    assert_eq!(Disclosure::everything().meet(&form), form);
    assert_eq!(owner.meet(&Disclosure::everything()), owner);
    assert!(
        Disclosure::everything()
            .meet(&Disclosure::everything())
            .shows("x")
    );
}

#[test]
fn disclosure_default_gives_nothing() {
    let nothing = Disclosure::default();
    assert!(!nothing.shows("name"));
    assert!(!nothing.meet(&Disclosure::everything()).shows("name"));
}

// ---- command ----

#[test]
fn command_builder_fills_the_wire_form() {
    let trail = Trail::default().enter(Frame::new("w", "1"), 4).unwrap();
    let command = Command::new(kn("Person"), "Update", &ck("person.update"))
        .on("p1")
        .arg("name", "Ada")
        .under(trail.clone());
    assert_eq!(command.what.command, "person.update");
    assert_eq!(command.what.record.as_deref(), Some("p1"));
    assert_eq!(command.what.args.len(), 1);
    assert_eq!(
        (
            command.what.args[0].path.as_str(),
            command.what.args[0].text.as_str()
        ),
        ("name", "Ada")
    );
    assert_eq!(command.trail, trail);
    assert!(command.what.expect.is_none() && command.what.step.is_none());
}
