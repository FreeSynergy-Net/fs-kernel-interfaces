//! The bounds of the object model (`fs_kernel_interfaces::object`): what a go-ahead is for, and the key of a profile. Needs
//! feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::object::Keyed as _;

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{
    Budget, Command, PROFILE_NAME_MAX, Permit, ProfileRef, Stamped, Used,
};
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn read(record: Option<&str>, text: &str) -> Stamped {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let seat = Context::from_connection(
        caller,
        Actor::Bot,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let mut command = Command::new(kn("Capture"), "Read", &ck("capture.read")).arg("as", text);
    if let Some(record) = record {
        command = command.on(record);
    }
    let sealed = ProfileRef::named("sealed").expect("a name");
    command.stamped_by_run(seat, Utc::from_millis(0), sealed)
}

/// W-1: the go-ahead is for what was checked, not for every command of the same key.
#[test]
fn a_go_ahead_for_one_record_does_not_clear_another() {
    let permit =
        Permit::of([ck("capture.read")], Vec::new(), Budget::default()).expect("plain keys");
    let cleared = permit
        .check(&read(Some("a"), "text"), &Used::default())
        .expect("listed")
        .answered(&[])
        .expect("cleared");
    assert!(cleared.is_for(&read(Some("a"), "text")));
    assert!(!cleared.is_for(&read(Some("b"), "text")), "another record");
    assert!(
        !cleared.is_for(&read(Some("a"), "image")),
        "another argument"
    );
    assert!(!cleared.is_for(&read(None, "text")), "no record");
}

/// B-12: the name of a profile is a bounded key.
#[test]
fn a_profile_name_is_a_bounded_key() {
    let longest = "a".repeat(PROFILE_NAME_MAX);
    let good = [
        "sealed",
        "session",
        "default",
        "ci",
        "default-miri",
        "2",
        "a_b.c",
        longest.as_str(),
    ];
    for name in good {
        assert_eq!(ProfileRef::named(name).expect(name).name(), name);
    }
    let too_long = "a".repeat(PROFILE_NAME_MAX + 1);
    let bad = [
        "",
        "-a",
        "_a",
        ".a",
        "Sealed",
        "a b",
        "a/b",
        "a`b",
        "a\n",
        "ä",
        too_long.as_str(),
    ];
    for name in bad {
        let refused = ProfileRef::named(name).expect_err(name);
        assert_eq!(
            (refused.kind().key(), refused.status().code()),
            ("bad-arguments", 400)
        );
        let other = ProfileRef::named("Sealed").expect_err("refused");
        let said = other.detail();
        assert_eq!(
            refused.detail(),
            said,
            "the refusal does not repeat the name"
        );
    }
}
