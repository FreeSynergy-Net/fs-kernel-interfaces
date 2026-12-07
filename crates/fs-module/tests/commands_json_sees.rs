//! `sees` of a parameter in `commands.json`: the argument names an object of another module the caller must be able to see.

use fs_module::{CommandKind, read_commands};

fn record(_: &str) -> CommandKind {
    CommandKind::Record
}

const JSON: &str = r#"{ "commands": [ { "capability": "comment.create", "params": [
      { "path": "context", "type": "reference", "required": true, "sees": "context.kind" },
      { "path": "context.kind", "type": "text", "required": true },
      { "path": "body", "type": "text" },
      { "path": "wrong", "type": "reference", "sees": 7 } ] } ] }"#;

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
            // a value that is no text declares nothing; the command then gets no proof and the module refuses it
            ("wrong", None),
        ]
    );
}
