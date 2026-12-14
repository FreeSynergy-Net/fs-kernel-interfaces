//! W-16: a field a check hangs on, there with the wrong type, refuses the file; missing stays tolerated.

use fs_kernel_module::{CommandKind, read_commands, read_kinds};

fn read(command: &str, param: &str) -> bool {
    let json = format!(
        r#"{{ "commands": [ {{ "capability": "a.b"{command}, "params": [ {{ "path": "p"{param} }} ] }} ] }}"#
    );
    read_commands(&json, |_| CommandKind::Record).is_ok()
}

#[test]
fn a_wrong_type_refuses_the_file() {
    assert!(read("", ""));
    for word in ["access", "object", "activity", "reads"] {
        assert!(read(&format!(r#", "{word}": "x""#), ""));
        for bad in ["1", "true", "null", "[]", "{}"] {
            assert!(!read(&format!(r#", "{word}": {bad}"#), ""), "{word}: {bad}");
        }
    }
    assert!(read("", r#", "required": true"#));
    for bad in ["1", r#""true""#, "null", "[]"] {
        assert!(!read("", &format!(r#", "required": {bad}"#)), "{bad}");
    }
    let params = r#"{ "commands": [ { "capability": "a.b", "params": {} } ] }"#;
    assert!(read_commands(params, |_| CommandKind::Record).is_err());
}

#[test]
fn kinds_that_are_no_list_refuse_the_file() {
    assert!(read_kinds("{}").is_ok());
    assert!(read_kinds(r#"{ "kinds": [ { "kind": "a" } ] }"#).is_ok());
    for bad in [
        r#"{ "kinds": {} }"#,
        r#"{ "kinds": null }"#,
        r#"{ "kinds": "task" }"#,
        r#"{ "kinds": [ { "kind": "a", "sets": {} } ] }"#,
        r#"{ "kinds": [ { "kind": "a", "absent": "search" } ] }"#,
    ] {
        assert!(read_kinds(bad).is_err(), "{bad}");
    }
}
