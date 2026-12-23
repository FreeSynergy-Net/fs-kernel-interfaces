//! OM-4c: from `commands.json` to the `Declaration` a module hands its wrapper, the fake's own declaration and stamp spy,
//! and the kit row "say `field`".

mod support;
use support::{catalog_exact, read_commands};
mod common;

use common::{at, call, cx};
use fs_kernel_interfaces::module::{ModuleCore, ModuleRead};
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_interfaces::object::{Command, Frame, Trail};
use fs_kernel_module::{
    CommandKind, FakeCore, FakeSource, Mode, UnsaidField, check_param_fields, declaration,
};

const JSON: &str = r#"{ "commands": [
  { "capability": "event.create", "object": "Event", "activity": "Create",
    "params": [ { "path": "all-day", "type": "flag", "field": "allDay" }, { "path": "title" } ] },
  { "capability": "event.purge", "object": "Event", "activity": "Delete", "human_only": true },
  { "capability": "event.list", "object": "Event", "activity": "View", "reads": "list" }
] }"#;

fn bot() -> fs_kernel_interfaces::module::Context {
    common::bot_cx("p")
}

fn read(text: &str) -> Vec<fs_kernel_module::DeclaredCommand> {
    read_commands(text, |_| CommandKind::default()).expect("reads")
}

#[test]
fn the_reader_fills_object_activity_human_only_reads_and_field() {
    let cmds = read(JSON);
    assert_eq!(cmds[0].object.as_deref(), Some("Event"));
    assert_eq!(cmds[0].activity.as_deref(), Some("Create"));
    assert!(!cmds[0].human_only && cmds[1].human_only);
    assert_eq!(cmds[2].reads.as_deref(), Some("list"));
    assert_eq!(cmds[0].params[0].field.as_deref(), Some("allDay"));
    assert_eq!(cmds[0].params[1].field, None);
    let d = declaration(&cmds).expect("complete");
    assert_eq!(
        d.keys().collect::<Vec<_>>(),
        ["event.create", "event.list", "event.purge"]
    );
    assert_eq!(
        d.admit("event.purge", &bot())
            .expect_err("people only")
            .detail(),
        "human-only"
    );
    assert_eq!(
        d.get("event.list").expect("declared").reads.as_deref(),
        Some("list")
    );
}

#[test]
fn an_unclear_human_only_word_refuses_the_file() {
    for word in [r#""yes""#, "1", "null", r#""false""#, "[]"] {
        let text =
            format!(r#"{{ "commands": [ {{ "capability": "a.b", "human_only": {word} }} ] }}"#);
        let said = support::catalog(&text).unwrap_err();
        assert_eq!(
            (said.code, said.path.as_str()),
            ("catalog-wrong-type", "commands[0].human_only"),
            "{word}"
        );
    }
    assert!(
        read(r#"{ "commands": [ { "capability": "a.b", "human_only": true } ] }"#)[0].human_only
    );
    assert!(
        !read(r#"{ "commands": [ { "capability": "a.b", "human_only": false } ] }"#)[0].human_only
    );
    assert!(!read(r#"{ "commands": [ { "capability": "a.b" } ] }"#)[0].human_only);
}

#[test]
fn d5_a_command_without_object_or_activity_refuses_the_whole_file() {
    for (lacking, name) in [
        (
            r#"{ "capability": "event.set", "activity": "Update" }"#,
            "object",
        ),
        (
            r#"{ "capability": "event.set", "object": "Event" }"#,
            "activity",
        ),
    ] {
        let text = format!(
            r#"{{ "commands": [ {{ "capability": "event.create", "object": "Event", "activity": "Create" }}, {lacking} ] }}"#
        );
        let said = catalog_exact(&text).expect_err("incomplete");
        assert_eq!(
            (said.code, said.path),
            ("catalog-missing-key", format!("commands[1].{name}"))
        );
    }
    // The same key twice is refused by the value itself.
    let twice = r#"{ "commands": [ { "capability": "a.b", "object": "A", "activity": "Create" },
                                   { "capability": "a.b", "object": "A", "activity": "Update" } ] }"#;
    assert!(declaration(&read(twice)).is_err());
}

#[test]
fn the_fake_declares_exactly_its_commands() {
    let core = FakeCore::new(Mode::Strict);
    let declared: Vec<&str> = core.declared().keys().collect();
    let mut offered: Vec<String> = FakeSource::commands()
        .into_iter()
        .map(|c| c.key.to_string())
        .collect();
    offered.sort();
    assert_eq!(declared, offered);
    let mv = core.declared().get("card.move").expect("declared");
    assert_eq!(
        (mv.kind.as_str(), mv.activity.as_str(), mv.human_only),
        ("Card", "Move", false)
    );
    assert!(
        core.declared()
            .handled_by(offered.iter().map(String::as_str))
            .is_ok()
    );
    assert!(core.declared().admit("card.nope", &cx("p")).is_err());
}

#[tokio::test(flavor = "current_thread")]
async fn d3_d4_the_fake_keeps_the_stamp_it_was_handed() {
    let (core, c) = (FakeCore::new(Mode::Strict), cx("p"));
    assert!(core.last_sent().is_none());
    let facts = core.declared().get("card.move").expect("declared").clone();
    let mut command =
        Command::new(facts.kind.clone(), &facts.activity, &facts.key).under(command_trail());
    command.what = call("card.move", "c1", &[("column", "done")]);
    core.apply(&command.stamped_by_connection(c.clone(), at()))
        .await
        .expect("moved");
    let seen = core.last_sent().expect("the stamp of the apply");
    assert_eq!(seen.at(), at());
    assert_eq!(seen.who().person(), c.person());
    assert_eq!(
        (
            seen.command().kind.as_str(),
            seen.command().activity.as_str()
        ),
        ("Card", "Move")
    );
    assert_eq!(seen.command().trail, command_trail());
}

fn command_trail() -> Trail {
    Trail::from_frames(vec![Frame::new("wf-1", "in-1")])
}

#[test]
fn a_parameter_that_looks_like_a_type_field_must_say_field() {
    let fields = |kind: &str| match kind {
        "Event" => vec!["allDay".to_owned(), "title".to_owned(), "start".to_owned()],
        _ => Vec::new(),
    };
    // Said: green. `title` is spelled like its field: green without `field`.
    assert_eq!(
        check_param_fields(&read(JSON), fields),
        Vec::<UnsaidField>::new()
    );
    // The event fault: `all-day` without `field`, the type field is `allDay`.
    let unsaid = r#"{ "commands": [ { "capability": "event.create", "object": "Event", "activity": "Create",
        "params": [ { "path": "all-day" }, { "path": "all_day" }, { "path": "calendar" } ] } ] }"#;
    let found = check_param_fields(&read(unsaid), fields);
    assert_eq!(found.len(), 2);
    assert_eq!(
        (
            found[0].command.as_str(),
            found[0].param.as_str(),
            found[0].field.as_str()
        ),
        ("event.create", "all-day", "allDay")
    );
    assert_eq!(found[1].param, "all_day");
    // Another kind has other fields: nothing is guessed across kinds.
    let other = unsaid.replace(r#""object": "Event""#, r#""object": "Task""#);
    assert_eq!(
        check_param_fields(&read(&other), fields),
        Vec::<UnsaidField>::new()
    );
}

#[test]
fn import_is_read_and_only_a_flag_will_do() {
    let command = |import: &str| {
        format!(
            r#"{{ "commands": [ {{ "capability": "a.b", "object": "A", "activity": "Create"{import} }} ] }}"#
        )
    };
    for (word, allowed) in [
        ("", false),
        (r#", "import": false"#, false),
        (r#", "import": true"#, true),
    ] {
        let declared = declaration(&read(&command(word))).expect("declares");
        assert_eq!(
            declared.get("a.b").expect("declared").import,
            allowed,
            "{word}"
        );
    }
    for word in [r#""true""#, "1", "null", "[]"] {
        let text = command(&format!(r#", "import": {word}"#));
        assert!(
            read_commands(&text, |_| CommandKind::default()).is_err(),
            "{word}"
        );
    }
}

#[test]
fn a_bad_object_word_refuses_the_whole_file() {
    for word in ["", "no kind", "1Event"] {
        let text = format!(
            r#"{{ "commands": [
  {{ "capability": "event.create", "object": "Event", "activity": "Create" }},
  {{ "capability": "event.move", "object": "{word}", "activity": "Update" }}
] }}"#
        );
        let no = catalog_exact(&text).expect_err("no kind name");
        assert_eq!(
            (no.code, no.path),
            ("catalog-bad-value", "commands[1].object".to_owned())
        );
    }
}

#[test]
fn seat_only_is_read_and_an_unclear_word_refuses_the_file() {
    for word in [r#""yes""#, "1", "null", "[]"] {
        let text =
            format!(r#"{{ "commands": [ {{ "capability": "a.b", "seat_only": {word} }} ] }}"#);
        assert_eq!(
            support::catalog(&text).unwrap_err().code,
            "catalog-wrong-type",
            "{word}"
        );
    }
    assert!(read(r#"{ "commands": [ { "capability": "a.b", "seat_only": true } ] }"#)[0].seat_only);
    assert!(
        !read(r#"{ "commands": [ { "capability": "a.b", "seat_only": false } ] }"#)[0].seat_only
    );
    assert!(!read(r#"{ "commands": [ { "capability": "a.b" } ] }"#)[0].seat_only);
}
