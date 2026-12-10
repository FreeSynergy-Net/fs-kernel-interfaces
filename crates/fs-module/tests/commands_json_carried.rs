//! The `carried` key of a parameter in `commands.json` (additive in 0.6.11): read, default, refusals.

use fs_module::{CommandKind, read_commands};

fn set(_: &str) -> CommandKind {
    CommandKind::default()
}

#[test]
fn a_carried_param_is_read_keeps_its_path_and_has_no_field() {
    let json = r#"{ "commands": [ { "capability": "person.update", "params": [
      { "path": "name", "type": "text", "field": "name" },
      { "path": "rev", "required": true, "carried": true } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert!(p[1].is_carried() && p[1].carried);
    assert_eq!((p[1].name.as_str(), p[1].field.as_deref()), ("rev", None));
    assert!(p[1].required);
    assert!(!p[0].is_carried());
}

#[test]
fn carried_is_false_when_absent_or_false() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "x", "type": "text" }, { "path": "y", "carried": false } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert!(!p[0].is_carried() && !p[1].is_carried());
}

#[test]
fn a_carried_param_with_a_field_is_refused() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "rev", "carried": true, "field": "revision" } ] } ] }"#;
    let err = read_commands(json, set).unwrap_err().to_string();
    assert!(
        err.contains("a.b") && err.contains("carried") && err.contains("field"),
        "{err}"
    );
}

#[test]
fn a_carried_param_without_path_is_refused() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "carried": true } ] } ] }"#;
    let err = read_commands(json, set).unwrap_err().to_string();
    assert!(err.contains("without `path`"), "{err}");
}

#[test]
fn a_carried_param_of_the_wrong_type_refuses_the_file() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "path": "rev", "carried": "yes" } ] } ] }"#;
    assert!(read_commands(json, set).is_err());
}

#[test]
fn a_carried_param_is_not_a_drawn_field_and_is_not_an_unsaid_field() {
    // `rev` folds to the type field `Rev`-like spelling, but a carried value sets no stored fact: not reported.
    let json = r#"{ "commands": [ { "capability": "a.b", "object": "Card", "params": [
      { "path": "all-day", "type": "bool" }, { "path": "re-v", "carried": true } ] } ] }"#;
    let cmds = read_commands(json, set).unwrap();
    let drawn = cmds[0].params.iter().filter(|p| !p.is_carried()).count();
    assert_eq!(drawn, 1);
    let found = fs_module::check_param_fields(&cmds, |_| vec!["rev".into(), "allDay".into()]);
    let names: Vec<_> = found.iter().map(|u| u.param.as_str()).collect();
    assert_eq!(names, ["all-day"]);
}
