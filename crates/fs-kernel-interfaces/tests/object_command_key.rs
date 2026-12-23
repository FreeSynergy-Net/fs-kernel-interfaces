//! The command key and the kind key in the contract: what is built from an object of them, and what is found by the text a
//! caller sent. The form of the two names is tested in `fs-kernel-types` (`contract_keys`).
//!
//! Pattern: Specification (one case per promise of a signature).

use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_types::MediaType;

use fs_kernel_formats::FormatSpec;
use fs_kernel_interfaces::module::{
    Actor, Caller, CommandFacts, Context, Declaration, KEY_SHOWN_MAX,
};
use fs_kernel_interfaces::object::{
    Budget, CheckedName, Command, CommandKey, KindKey, KindName, Made, Object, Permit, ReadLimits,
    Reading, ReadingBreach,
};
use fs_kernel_interfaces::owner::fake::person;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn human() -> Context {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn facts(key: &str) -> CommandFacts {
    CommandFacts::new(ck(key), kn("Note"), "Create").for_import()
}

struct Note(KindName);

impl Object for Note {
    fn id(&self) -> &'static str {
        "n1"
    }

    fn kind(&self) -> &KindName {
        &self.0
    }
}

#[test]
fn a_command_carries_exactly_the_text_of_its_key() {
    let key = ck("note.document.block-2.add_all");
    let built = Command::new(kn("Note"), "Add", &key);
    assert_eq!(built.what.command, "note.document.block-2.add_all");
    let of_object = Note(kn("Note")).command("Add", &key);
    assert_eq!(of_object.what.command, "note.document.block-2.add_all");
    assert_eq!(of_object.what.record.as_deref(), Some("n1"));
}

#[test]
fn a_declared_key_is_found_by_the_text_of_a_caller_and_nothing_else_is() {
    let declared = Declaration::of(vec![facts("note.create")]).unwrap();
    let permit = Permit::of([ck("note.create")], Vec::new(), Budget::default()).unwrap();
    let who = human();
    assert!(declared.get("note.create").is_some());
    assert!(declared.admit("note.create", &who).is_ok());
    assert!(permit.lists("note.create"));
    let long = "n".repeat(400);
    for text in [
        "note.delete",
        "Note.create",
        "note..create",
        "",
        long.as_str(),
    ] {
        assert!(declared.get(text).is_none(), "{text:?}");
        let refused = declared.admit(text, &who).expect_err("not declared");
        assert_eq!(
            (refused.kind().key(), refused.status().code()),
            ("unknown-command", 404),
            "{text:?}"
        );
        assert!(refused.detail().len() <= KEY_SHOWN_MAX, "{text:?}");
        assert!(!permit.lists(text), "{text:?}");
    }
}

#[test]
fn a_declaration_refuses_a_key_twice() {
    let refused = Declaration::of(vec![facts("note.create"), facts("note.create")]).unwrap_err();
    assert_eq!(
        (refused.kind().key(), refused.status().code()),
        ("bad-arguments", 400)
    );
    assert!(
        refused.detail().contains("note.create"),
        "{}",
        refused.detail()
    );
}

#[test]
fn a_permit_refuses_a_profile_key_and_takes_every_other() {
    for key in ["profile.get", "profile.member.add"] {
        assert!(
            Permit::of([ck(key)], Vec::new(), Budget::default()).is_err(),
            "{key}"
        );
    }
    for key in ["profiles.get", "note.profile.get", "note.create"] {
        let permit =
            Permit::of([ck(key)], Vec::new(), Budget::default()).expect("no profile command");
        assert!(permit.lists(key), "{key}");
    }
}

#[test]
fn a_word_that_makes_no_key_is_not_allowed_to_be_imported() {
    let declared = Declaration::of(vec![facts("note.create"), facts("note.member.add")]).unwrap();
    let note = KindKey::parse("note").unwrap();
    let limits = ReadLimits::new(u64::MAX, usize::MAX);
    let long = "w".repeat(200);
    for word in ["Create", "", "a..b", "create ", long.as_str()] {
        let mut reading = Reading::default();
        reading.made = vec![Made::record(0), Made::added(1, word, 0)];
        assert_eq!(
            reading.checked(&note, &declared, limits).unwrap_err(),
            [ReadingBreach::WordNotAllowed(word.to_owned())],
            "{word:?}"
        );
    }
    let mut reading = Reading::default();
    reading.made = vec![Made::record(0), Made::added(1, "member.add", 0)];
    assert_eq!(
        reading.checked(&note, &declared, limits).unwrap_err(),
        [ReadingBreach::WordNeverImported("member.add".to_owned())]
    );
}

#[test]
fn the_kind_key_of_the_formats_is_the_one_of_the_contract() {
    let key: fs_kernel_formats::KindKey = KindKey::parse("note.document").unwrap();
    let mut spec = FormatSpec::new(MediaType::new("text/markdown").expect("a media type"));
    spec.shapes.push(key.clone());
    assert_eq!(spec.shapes, [key]);
}
