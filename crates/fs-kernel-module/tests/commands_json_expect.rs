//! The `expect` key of a command in `commands.json` (additive in 0.6.12): read, default, refusals, and the declaration check.

mod support;
use fs_kernel_interfaces::object::Keyed as _;
use fs_kernel_module::{CatalogProblem, CommandKind, Expect, declaration};
use support::read_commands;

fn record(_: &str) -> CommandKind {
    CommandKind::Record
}

fn one(expect: &str) -> String {
    format!(
        r#"{{ "commands": [ {{ "capability": "p.update", "object": "P", "activity": "Update"{expect} }} ] }}"#
    )
}

#[test]
fn absent_is_none_a_known_word_is_read_and_an_unknown_one_is_kept() {
    let read = |expect: &str| {
        read_commands(&one(expect), record)
            .unwrap()
            .remove(0)
            .expect
    };
    assert_eq!(read(""), Expect::None);
    assert_eq!(read(r#", "expect": "none""#), Expect::None);
    assert_eq!(read(r#", "expect": "required""#), Expect::Required);
    // a word outside `none` and `required` is refused, never kept
    let err = read_commands(&one(r#", "expect": "optional""#), record).unwrap_err();
    assert_eq!(
        (err.code, err.path.as_str()),
        ("catalog-bad-value", "commands[0].expect")
    );
}

#[test]
fn a_non_text_expect_refuses_the_file() {
    for bad in ["true", "1", "null", "[]"] {
        let err = read_commands(&one(&format!(r#", "expect": {bad}"#)), record).unwrap_err();
        assert!(matches!(err, CatalogProblem { .. }), "{bad}");
    }
}

#[test]
fn required_is_for_a_record_command_only() {
    let json = one(r#", "expect": "required""#);
    assert!(declaration(&read_commands(&json, record).unwrap()).is_ok());
    let on_set = read_commands(&json, |_| CommandKind::Set).unwrap();
    let refused = declaration(&on_set).unwrap_err();
    assert_eq!(
        (refused.kind().key(), refused.status().code()),
        ("bad-arguments", 400)
    );
    // `none` on a set command is fine.
    assert!(declaration(&read_commands(&one(""), |_| CommandKind::Set).unwrap()).is_ok());
}
