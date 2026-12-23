//! Pattern: Arrange-Act-Assert (the sheet keys `rights`, `owned` and `rules` of `catalog/commands.json`, read back).

mod support;
use support::{read_kinds, read_rights};

const SHEET: &str = r#"{
  "rights": "owner-only",
  "kinds": [{
    "kind": "workflow",
    "sets": [{"set": "records", "version": 1}],
    "owned": ["steps"],
    "rules": [{"word": "delete", "says": "workflow.rule.me",
               "spec": {"kind": "not", "1.kind": "record.is-anchor"}}]
  }]
}"#;

#[test]
fn rights_owned_and_rules_are_read() {
    assert_eq!(read_rights(SHEET).unwrap().as_deref(), Some("owner-only"));
    let kinds = read_kinds(SHEET).unwrap();
    assert_eq!(
        kinds[0]
            .owned
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["steps"]
    );
    let rule = &kinds[0].rules[0];
    assert_eq!(
        (rule.word.to_string().as_str(), rule.says.as_str()),
        ("delete", "workflow.rule.me")
    );
    assert_eq!(rule.spec.kind, "not");
    assert_eq!(rule.spec.parts[0].kind, "record.is-anchor");
}

#[test]
fn a_sheet_without_the_keys_reads_as_before() {
    let plain = r#"{"kinds": [{"kind": "recipe", "sets": []}]}"#;
    assert_eq!(read_rights(plain).unwrap(), None);
    let kinds = read_kinds(plain).unwrap();
    assert!(kinds[0].owned.is_empty() && kinds[0].rules.is_empty());
}

#[test]
fn a_broken_rule_or_owned_entry_refuses_the_file() {
    for broken in [
        r#"{"kinds":[{"kind":"a","rules":[{"word":"delete","spec":{"kind":"all"}}]}]}"#, // no `says`
        r#"{"kinds":[{"kind":"a","rules":[{"word":"delete","says":"t"}]}]}"#,            // no spec
        r#"{"kinds":[{"kind":"a","rules":[{"word":"delete","says":"t","spec":{"kind":1}}]}]}"#, // pair no text
        r#"{"kinds":[{"kind":"a","owned":[1]}]}"#,
        r#"{"kinds":[{"kind":"a","owned":["Not A Part"]}]}"#, // no part name
        r#"{"kinds":[{"kind":"a","rules":[{"word":"no word","says":"t","spec":{"kind":"all","1.kind":"x"}}]}]}"#, // no command word
        r#"{"kinds":[{"kind":"a","owned":"steps"}]}"#,
    ] {
        assert!(read_kinds(broken).is_err(), "{broken}");
    }
    assert!(read_rights(r#"{"rights": 1}"#).is_err());
}
