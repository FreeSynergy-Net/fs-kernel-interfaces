//! OM-4c: the declaration of a module's commands (`Declaration`), the value the wrapper asks before the rules.
//! Rows D1 and D2 as far as the value decides them, D5 (an incomplete declaration is refused whole) and D6 (declared = handled).
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{
    Actor, Caller, CommandFacts, Context, Declaration, KEY_SHOWN_MAX, READ_SET,
};
use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_interfaces::object::ProfileRef;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_interfaces::owner::fake::person;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn cx(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(
        caller,
        actor,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn human() -> Context {
    cx(Actor::Person)
}

fn bot() -> Context {
    cx(Actor::Bot)
}

fn notes() -> Declaration {
    Declaration::of(vec![
        CommandFacts::new(ck("note.create"), kn("Note"), "Create"),
        CommandFacts::new(ck("note.purge"), kn("Note"), "Delete").for_people_only(),
        CommandFacts::new(ck("note.list"), kn("Note"), "View").reading("list"),
    ])
    .expect("complete")
}

#[test]
fn d1_a_key_outside_the_declaration_is_unknown_for_everybody() {
    let d = notes();
    for who in [human(), bot()] {
        let r = d.admit("note.nope", &who).expect_err("not declared");
        assert_eq!(
            (r.kind().key(), r.status().code()),
            ("unknown-command", 404)
        );
    }
    // Not a prefix, not another case, not with space around: a key is declared exactly or not at all.
    for near in ["note", "note.create ", "Note.create", "note.create.x", ""] {
        assert!(d.admit(near, &human()).is_err(), "{near:?}");
    }
    assert_eq!(
        Declaration::default()
            .admit("note.create", &human())
            .expect_err("empty")
            .status()
            .code(),
        404
    );
}

#[test]
fn d1_the_refusal_shows_only_key_characters_and_not_more_than_the_cap() {
    let d = notes();
    let long = "x".repeat(KEY_SHOWN_MAX * 3);
    assert_eq!(
        d.admit(&long, &human()).expect_err("long").detail().len(),
        KEY_SHOWN_MAX
    );
    let odd = d
        .admit("a b\n<c>\u{202e}.d-e_f", &human())
        .expect_err("odd");
    assert_eq!(odd.detail(), "abc.d-e_f");
}

#[test]
fn d2_human_only_refuses_a_bot_and_lets_a_person_through() {
    let d = notes();
    let r = d.admit("note.purge", &bot()).expect_err("a bot");
    assert_eq!(
        (r.kind().key(), r.status().code(), r.detail()),
        ("forbidden", 403, "human-only")
    );
    assert!(
        d.admit("note.purge", &human())
            .expect("a person")
            .human_only
    );
    // K1: a person's context that belongs to a RUN is not the person: a workflow step never sends a people-only command.
    let step = human().in_run(ProfileRef::named("sealed").expect("a name"));
    let r = d
        .admit("note.purge", &step)
        .expect_err("a run on a person's context");
    assert_eq!((r.status().code(), r.detail()), (403, "human-only"));
    assert!(
        d.admit("note.create", &step).is_ok(),
        "a run may send what is not people-only"
    );
    // A command that is not human-only is open to both; the rules decide after.
    assert!(d.admit("note.create", &bot()).is_ok());
}

#[test]
fn the_facts_are_what_was_declared_and_the_keys_are_sorted() {
    let d = notes();
    let list = d.get("note.list").expect("declared");
    assert_eq!(
        (
            list.kind.as_str(),
            list.activity.as_str(),
            list.reads.as_deref()
        ),
        ("Note", "View", Some("list"))
    );
    assert_eq!(d.get("note.create").expect("declared").reads, None);
    assert!(d.get("note.nope").is_none());
    assert_eq!(
        d.keys().collect::<Vec<_>>(),
        ["note.create", "note.list", "note.purge"]
    );
}

#[test]
fn d5_an_incomplete_declaration_is_refused_as_a_whole() {
    let good = || CommandFacts::new(ck("note.create"), kn("Note"), "Create");
    let broken = [
        CommandFacts::new(ck("note.set"), kn("Note"), " "),
        CommandFacts::new(ck("note.set"), kn("Note"), "View").reading(""),
        // K2: a read word the wrapper has no door for fails at the start, not at the first call.
        CommandFacts::new(ck("note.set"), kn("Note"), "View").reading("lst"),
        CommandFacts::new(ck("note.set"), kn("Note"), "View").reading("List"),
        CommandFacts::new(ck("note.set"), kn("Note"), "View").reading("create"),
        good(),
    ];
    for bad in broken {
        let r = Declaration::of(vec![good(), bad.clone()]).expect_err("incomplete");
        assert_eq!(
            (r.kind().key(), r.status().code()),
            ("bad-arguments", 400),
            "{bad:?}"
        );
    }
    assert!(Declaration::of(vec![good()]).is_ok());
    // Every word of the shipped read set is a read word.
    for word in ["get", "list", "search"] {
        let read = CommandFacts::new(ck("note.read"), kn("Note"), "View").reading(word);
        assert!(Declaration::of(vec![read]).is_ok(), "{word} of {READ_SET}");
    }
    assert_eq!(
        Declaration::of(Vec::new()).expect("nothing declared"),
        Declaration::default()
    );
}

#[test]
fn d6_declared_and_handled_must_be_the_same_set() {
    let d = notes();
    // The read word needs no handler: the wrapper answers it.
    assert!(d.handled_by(["note.purge", "note.create"]).is_ok());
    let missing = d
        .handled_by(["note.create"])
        .expect_err("purge has no handler");
    assert!(
        missing.detail().contains("note.purge"),
        "{}",
        missing.detail()
    );
    let extra = d
        .handled_by(["note.create", "note.purge", "note.hidden"])
        .expect_err("not declared");
    assert!(extra.detail().contains("note.hidden"), "{}", extra.detail());
    // A handler for a read word would be a second door for a read.
    let second_door = d
        .handled_by(["note.create", "note.purge", "note.list"])
        .expect_err("read word");
    assert!(
        second_door.detail().contains("note.list"),
        "{}",
        second_door.detail()
    );
    assert!(
        Declaration::default()
            .handled_by(std::iter::empty::<&str>())
            .is_ok()
    );
}

/// OE-4a: the `sees` facts are kept as declared, and one that cannot be kept refuses the whole declaration.
#[test]
fn sees_is_kept_as_declared_and_a_fault_refuses_the_declaration() {
    let good = CommandFacts::new(ck("comment.create"), kn("Comment"), "Create")
        .seeing("context", "context.kind");
    let declared = Declaration::of(vec![good.clone()]).unwrap();
    let kept = &declared.get("comment.create").unwrap().sees;
    assert_eq!(kept.len(), 1);
    assert_eq!(
        (kept[0].param.as_str(), kept[0].kind_in.as_str()),
        ("context", "context.kind")
    );

    let base = || CommandFacts::new(ck("comment.create"), kn("Comment"), "Create");
    let many = (0..=fs_kernel_interfaces::object::PROOFS_MAX)
        .fold(base(), |facts, n| facts.seeing(&format!("p{n}"), "kind"));
    let faults = [
        ("an empty parameter", base().seeing("", "kind")),
        ("an empty kind parameter", base().seeing("context", " ")),
        ("names itself", base().seeing("context", "context")),
        (
            "one parameter twice",
            base().seeing("context", "a").seeing("context", "b"),
        ),
        (
            "a sees parameter as the kind of another",
            base().seeing("a", "b").seeing("b", "kind"),
        ),
        ("more than a command carries proofs", many),
        (
            "on a read word",
            base().reading("get").seeing("context", "kind"),
        ),
    ];
    for (what, facts) in faults {
        let refused = Declaration::of(vec![facts]).expect_err(what);
        assert_eq!(refused.kind().key(), "bad-arguments", "{what}");
    }
}

#[test]
fn import_is_declared_per_command_and_never_for_a_read_word() {
    let plain = CommandFacts::new(ck("note.create"), kn("Note"), "Create");
    assert!(!plain.import, "missing = not from a file");
    assert!(plain.for_import().import);
    let read = CommandFacts::new(ck("note.list"), kn("Note"), "View")
        .reading("list")
        .for_import();
    assert_eq!(
        Declaration::of(vec![read]).unwrap_err().kind().key(),
        "bad-arguments"
    );
}
