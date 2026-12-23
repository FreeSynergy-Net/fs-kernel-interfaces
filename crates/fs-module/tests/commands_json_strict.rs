//! A catalog is read STRICTLY: a value of the wrong type or a key nobody knows refuses the file, with the code and the path of the field.

mod support;
use fs_kernel_module::CommandKind;
use support::{catalog, read_commands};

fn set(_: &str) -> CommandKind {
    CommandKind::Set
}

#[test]
fn a_broken_type_of_a_dialog_field_refuses_the_file_with_its_path() {
    for (param, code, path) in [
        (r#""min": "zero""#, "catalog-wrong-type", "min"),
        (r#""max": [1]"#, "catalog-wrong-type", "max"),
        (r#""group": 7"#, "catalog-wrong-type", "group"),
        (r#""hint": {"a": 1}"#, "catalog-wrong-type", "hint"),
        (r#""choices": "yes""#, "catalog-wrong-type", "choices"),
        (
            r#""choices": [ { "value": "ok" } ]"#,
            "catalog-missing-key",
            "choices[0].label",
        ),
        (r#""choices": [ 5 ]"#, "catalog-not-object", "choices[0]"),
        (r#""order": "first""#, "catalog-wrong-type", "order"),
        (r#""repeats": "yes""#, "catalog-wrong-type", "repeats"),
        (r#""default": {"a": 1}"#, "catalog-bad-value", "default"),
        (r#""default": [1, null]"#, "catalog-bad-value", "default"),
    ] {
        let json = format!(
            r#"{{ "commands": [ {{ "capability": "a.b", "params": [ {{ "path": "n", {param} }} ] }} ] }}"#
        );
        let said = catalog(&json).unwrap_err();
        assert_eq!(said.code, code, "{param}");
        assert_eq!(
            said.path,
            format!("commands[0].params[0].{path}"),
            "{param}"
        );
    }
}

#[test]
fn a_broken_revert_one_of_or_alternative_refuses_the_file() {
    for (command, code, path) in [
        (r#""revert": ["x"]"#, "catalog-wrong-type", "revert"),
        (r#""one_of": "record""#, "catalog-wrong-type", "one_of"),
        (
            r#""one_of": [ ["a", 5] ]"#,
            "catalog-bad-value",
            "one_of[0]",
        ),
        (r#""one_of": [ "x" ]"#, "catalog-bad-value", "one_of[0]"),
        (r#""one_of": [ [] ]"#, "catalog-bad-value", "one_of[0]"),
    ] {
        let json = format!(r#"{{ "commands": [ {{ "capability": "a.b", {command} }} ] }}"#);
        let said = catalog(&json).unwrap_err();
        assert_eq!(
            (said.code, said.path.as_str()),
            (code, format!("commands[0].{path}").as_str()),
            "{command}"
        );
    }
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "path": "q", "order": 1.5, "default": [1, true] } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params[0];
    assert_eq!(
        (p.order, p.default.clone()),
        (Some(1.5), vec!["1".to_owned(), "true".to_owned()])
    );
}

#[test]
fn a_question_on_a_param_is_an_unknown_key_and_refuses_the_file() {
    let json = r#"{ "commands": [ { "capability": "a.b",
      "params": [ { "path": "p", "question": "x.q" } ] } ] }"#;
    let said = catalog(json).unwrap_err();
    assert_eq!(
        (said.code, said.path.as_str()),
        ("catalog-unknown-key", "commands[0].params[0].question")
    );
}

#[test]
fn a_wrong_type_of_label_and_question_refuses_the_file() {
    for (command, path) in [
        (r#""question": 7"#, "question"),
        (r#""question": ["x"]"#, "question"),
        (r#""label": 3"#, "label"),
        (
            r#""params": [ { "path": "p", "label": ["y"] } ]"#,
            "params[0].label",
        ),
    ] {
        let json = format!(r#"{{ "commands": [ {{ "capability": "a.b", {command} }} ] }}"#);
        let said = catalog(&json).unwrap_err();
        assert_eq!(
            (said.code, said.path),
            ("catalog-wrong-type", format!("commands[0].{path}")),
            "{command}"
        );
    }
}
