//! `sees` of a parameter in `commands.json`: the argument names an object of another module the caller must be able to see.

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]

use fs_module::{CommandKind, read_commands};

fn record(_: &str) -> CommandKind {
    CommandKind::Record
}

const JSON: &str = r#"{ "commands": [ { "capability": "comment.create", "params": [
      { "path": "context", "type": "reference", "required": true, "sees": "context.kind" },
      { "path": "context.kind", "type": "text", "required": true },
      { "path": "body", "type": "text" } ] } ] }"#;

#[test]
fn sees_names_the_parameter_that_carries_the_kind() {
    let commands = read_commands(JSON, record).unwrap();
    let params = &commands[0].params;
    let sees: Vec<(&str, Option<&str>)> = params
        .iter()
        .map(|p| (p.name.as_str(), p.sees.as_deref()))
        .collect();
    assert_eq!(
        sees,
        [
            ("context", Some("context.kind")),
            ("context.kind", None),
            ("body", None),
        ]
    );
}

/// Read as missing, an unclear `sees` would let a reference through unchecked: the file is refused as a whole.
#[test]
fn a_sees_that_is_no_text_refuses_the_file() {
    for wrong in ["7", "true", "null", "[\"context.kind\"]"] {
        let json = JSON.replace(
            r#"{ "path": "body", "type": "text" }"#,
            &format!(r#"{{ "path": "body", "type": "reference", "sees": {wrong} }}"#),
        );
        assert!(read_commands(&json, record).is_err(), "sees: {wrong}");
    }
}

/// OE-4a: the declaration carries every `sees` of the file, and a `sees` that names no parameter is a fault.
#[test]
fn the_declaration_carries_sees_and_refuses_one_that_names_no_parameter() {
    let said = JSON.replace(
        r#""capability": "comment.create","#,
        r#""capability": "comment.create", "object": "Comment", "activity": "Create","#,
    );
    let declared = fs_module::declaration(&read_commands(&said, record).unwrap()).unwrap();
    let facts = declared.get("comment.create").unwrap();
    let sees: Vec<(&str, &str)> = facts
        .sees
        .iter()
        .map(|s| (s.param.as_str(), s.kind_in.as_str()))
        .collect();
    assert_eq!(sees, [("context", "context.kind")]);

    let nowhere = said.replace(r#""sees": "context.kind""#, r#""sees": "context.sort""#);
    let refused = fs_module::declaration(&read_commands(&nowhere, record).unwrap());
    assert_eq!(
        refused.expect_err("names no parameter").kind,
        "bad-arguments"
    );
    let itself = said.replace(r#""sees": "context.kind""#, r#""sees": "context""#);
    let refused = fs_module::declaration(&read_commands(&itself, record).unwrap());
    assert_eq!(refused.expect_err("names itself").kind, "bad-arguments");
}
