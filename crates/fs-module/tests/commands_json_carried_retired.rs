//! The `carried` key of a parameter in `commands.json` is retired in 0.7.0: the file is refused (fail closed), never read as an unknown key.

use fs_kernel_module::{CommandKind, read_commands};

fn set(_: &str) -> CommandKind {
    CommandKind::default()
}

#[test]
fn a_param_with_carried_refuses_the_file() {
    for flag in ["true", "false"] {
        let json = format!(
            r#"{{ "commands": [ {{ "capability": "a.b", "params": [ {{ "path": "rev", "carried": {flag} }} ] }} ] }}"#
        );
        let err = read_commands(&json, set).unwrap_err().to_string();
        assert!(
            err.contains("a.b") && err.contains("rev") && err.contains("carried"),
            "{err}"
        );
    }
}

#[test]
fn a_param_without_carried_is_read_as_before() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "path": "x", "type": "text" } ] } ] }"#;
    assert_eq!(read_commands(json, set).unwrap()[0].params.len(), 1);
}
