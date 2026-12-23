//! `Param.source` (P1 of the decision "dependent choice", `ParamSource`): read tolerantly, `vars()` and `expand(..)` of the template.
//!
//! Pattern: none (test).

mod support;
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_module::{CommandKind, ParamSource};
use support::read_commands;

fn set(_: &str) -> CommandKind {
    CommandKind::Set
}

#[test]
fn source_is_read_from_the_catalog_and_missing_is_none() {
    let c = read_commands(include_str!("data/planning-commands.json"), set).unwrap();
    let find = |k: &str, n: &str| {
        let cmd = c.iter().find(|c| c.key.as_str() == k).unwrap();
        cmd.params
            .iter()
            .find(|p| p.name == n)
            .unwrap()
            .source
            .clone()
    };
    let want = ParamSource::new("rows@1.0.0", "lanes:column:{board}");
    assert_eq!(find("task.create", "column"), Some(want.clone()));
    assert_eq!(find("card.move", "column"), Some(want));
    assert_eq!(find("task.create", "title"), None);
    assert_eq!(find("task.create", "board"), None);
}

#[test]
fn a_broken_template_or_a_missing_form_refuses_the_file_an_unknown_variable_stays() {
    for (source, code) in [
        (
            r#"{ "form": "rows@1.0.0", "scope": "lanes:{board" }"#,
            "catalog-bad-value",
        ),
        (r#"{ "scope": "lanes:x" }"#, "catalog-missing-key"),
        (r#""rows@1.0.0""#, "catalog-not-object"),
    ] {
        let json = format!(
            r#"{{ "commands": [ {{ "capability": "a.b", "params": [ {{ "path": "p", "source": {source} }} ] }} ] }}"#
        );
        assert_eq!(
            read_commands(&json, set).unwrap_err().code,
            code,
            "{source}"
        );
    }
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "ghost", "source": { "form": "rows@1.0.0", "scope": "lanes:{nobody}" } } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert_eq!(p[0].source.as_ref().unwrap().vars(), ["nobody"]);
}

#[test]
fn vars_names_the_parameters_of_the_template() {
    let s = ParamSource::new("rows@1.0.0", "lanes:column:{board}");
    assert_eq!(s.vars(), ["board"]);
    let twice = ParamSource::new("rows@1.0.0", "lanes:{a}:{b}:{a}");
    assert_eq!(twice.vars(), ["a", "b"]);
    let none = ParamSource::new("rows@1.0.0", "all").vars().len();
    assert_eq!(none, 0);
}

#[test]
fn expand_puts_the_value_in_unencoded_and_empty_or_unknown_is_none() {
    let s = ParamSource::new("rows@1.0.0", "lanes:column:{board}");
    let board = |n: &str| (n == "board").then_some("b1");
    assert_eq!(s.expand(board).as_deref(), Some("lanes:column:b1"));
    let colon = |_: &str| Some("a:b c");
    assert_eq!(s.expand(colon).as_deref(), Some("lanes:column:a:b c"));
    assert_eq!(s.expand(|_| Some("")), None, "empty value");
    assert_eq!(s.expand(|_| None), None, "unknown variable");
    assert_eq!(
        ParamSource::new("f@1.0.0", "x{").expand(|_| Some("v")),
        None
    );
}
