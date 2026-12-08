//! The typed face beside the text fields: what goes in as an object comes out as the same object, and a bad text is
//! an error, never a silent empty.

use fs_interfaces::decision::ReasonCode;
use fs_interfaces::module::{CommandFacts, Refusal, SourceLevel, Verdict};
use fs_interfaces::object::{
    AtEdge, Budget, CheckedName, Command, CommandKey, KindName, Object, ObjectRef, Permit,
};

fn kind(text: &str) -> KindName {
    KindName::parse(text).expect("a kind")
}

fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a key")
}

#[test]
fn a_command_built_from_objects_reads_back_as_the_same_objects() {
    let command = Command::named(&kind("Person"), "Update", &key("person.update"));
    assert_eq!(command.kind_name(), Ok(kind("Person")));
    assert_eq!(command.command_key(), Ok(key("person.update")));
    let object = ObjectRef::named(&kind("Person"), "urn:uuid:1");
    assert_eq!(object.kind_name(), Ok(kind("Person")));
    let own = object.command_keyed("Update", &key("person.update"));
    assert_eq!(own.command_key(), Ok(key("person.update")));
    assert_eq!(own.what.record.as_deref(), Some("urn:uuid:1"));
}

#[test]
fn a_bad_text_is_an_error_on_every_reader() {
    let command = Command::new("", "Update", "*");
    assert!(command.kind_name().is_err());
    assert!(command.command_key().is_err());
    assert!(ObjectRef::new("a b", "x").kind_name().is_err());
    let facts = CommandFacts::new("nodot", "1x", "Update");
    assert!(facts.command_key().is_err());
    assert!(facts.kind_name().is_err());
}

#[test]
fn the_edge_refusal_does_not_repeat_the_text() {
    let no: Refusal = CommandKey::at_edge("SECRET WORD").expect_err("no key");
    assert!(!format!("{no:?}").contains("SECRET"));
}

#[test]
fn checked_keys_do_not_open_the_permit() {
    let listed =
        Permit::of_keys([key("person.update")], Vec::new(), Budget::default()).expect("a permit");
    assert!(listed.lists_key(&key("person.update")));
    assert!(!listed.lists_key(&key("person.delete")));
    assert!(Permit::of_keys([key("profile.set")], Vec::new(), Budget::default()).is_err());
}

#[test]
fn a_no_keeps_its_code_and_a_free_text_no_stays_a_no() {
    const NOT_THE_OWNER: ReasonCode = ReasonCode::fixed("not-the-owner");
    let no = Verdict::deny_code(&NOT_THE_OWNER);
    assert!(!no.is_allowed());
    assert_eq!(no, Verdict::deny("not-the-owner"));
    assert_eq!(no.reason_code(), Ok(Some(NOT_THE_OWNER)));
    let free = Verdict::deny("Go Away");
    assert!(free.reason_code().is_err());
    assert!(!free.is_allowed());
    assert_eq!(Verdict::Allow.reason_code(), Ok(None));
}

#[test]
fn a_level_serves_itself_and_everything_below() {
    let three = SourceLevel::from_wire(3);
    assert!(three.serves(SourceLevel::from_wire(2)));
    assert!(three.serves(three));
    assert!(!three.serves(SourceLevel::from_wire(4)));
    assert_eq!(three.wire(), 3);
}
