//! The command key and the kind key where `commands.json` is read and where `check_sets` compares them.
//!
//! Pattern: Specification (one case per promise of a signature).

mod support;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindKey};
use fs_kernel_module::{Access, CommandKind, DeclaredCommand, DeclaredKind, check_sets};
use support::{read_commands, read_kinds};

const SECRET: &str = "Secret Text";

fn read(command: &str) -> Result<Vec<DeclaredCommand>, String> {
    let json = format!(r#"{{ "commands": [ {command} ] }}"#);
    read_commands(&json, |_| CommandKind::Record).map_err(|e| e.to_string())
}

#[test]
fn a_capability_that_is_no_command_key_refuses_the_file_without_repeating_it() {
    for capability in [SECRET, "note", "note.*", ""] {
        let said = read(&format!(r#"{{ "capability": "{capability}" }}"#)).unwrap_err();
        assert_eq!(
            said, "catalog-bad-value at `commands[0].capability`",
            "{capability:?}"
        );
        assert!(!said.contains(SECRET), "{said}");
    }
}

#[test]
fn a_revert_that_is_no_command_key_refuses_the_file() {
    let good = read(r#"{ "capability": "note.delete", "revert": "note.restore" }"#).unwrap();
    assert_eq!(
        good[0].revert.as_ref().map(CheckedName::as_str),
        Some("note.restore")
    );
    for revert in [SECRET, "restore", ""] {
        let json = format!(r#"{{ "capability": "note.delete", "revert": "{revert}" }}"#);
        let said = read(&json).unwrap_err();
        assert_eq!(
            said, "catalog-bad-value at `commands[0].revert`",
            "{revert:?}"
        );
    }
}

#[test]
fn a_kind_that_is_no_kind_key_refuses_the_file_without_repeating_it() {
    for kind in [SECRET, "Note", ""] {
        let json = format!(r#"{{ "kinds": [ {{ "kind": "{kind}" }} ] }}"#);
        let said = read_kinds(&json).unwrap_err().to_string();
        assert_eq!(said, "catalog-bad-value at `kinds[0].kind`", "{kind:?}");
        assert!(!said.contains(SECRET), "{said}");
    }
}

fn command(key: &str, access: &str, revert: Option<&str>) -> DeclaredCommand {
    let of = |text: &str| CommandKey::parse(text).expect("a command key");
    let mut command = DeclaredCommand::new(of(key), CommandKind::Record);
    command.access = Some(Access::from_word(access));
    command.revert = revert.map(of);
    command
}

/// The kind `note.document` in `records.trash`, with every function offered; `back` is what `delete` names as its way back.
fn trashed(back: &str) -> Vec<String> {
    let kind = DeclaredKind::new(KindKey::parse("note.document").expect("a kind key"))
        .with_set("records.trash", 1);
    let commands = [
        command("note.document.create", "write", None),
        command("note.document.update", "write", None),
        command("note.document.delete", "delete", Some(back)),
        command(
            "note.document.restore",
            "write",
            Some("note.document.delete"),
        ),
        command("note.document.purge", "delete", None),
        command("note.document.get", "read", None),
        command("note.document.list", "read", None),
        command("note.document.search", "read", None),
    ];
    check_sets(&[kind], &commands, &FunctionSets::shipped())
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_kind_with_a_dot_matches_its_own_commands_and_revert_is_compared_as_a_key() {
    assert_eq!(trashed("note.document.restore"), Vec::<String>::new());
    assert_eq!(
        trashed("note.restore"),
        ["set-function-revert: note.document.delete"]
    );
}

#[test]
fn a_command_of_the_kind_outside_its_sets_is_named_by_its_whole_key() {
    let kind = DeclaredKind::new(KindKey::parse("note.document").expect("a kind key"));
    // `get` is a read word of the shipped sets; a write under that word is red.
    let commands = [command("note.document.get", "write", None)];
    let found: Vec<String> = check_sets(&[kind], &commands, &FunctionSets::shipped())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found, ["set-word-other-access: note.document.get"]);
}
