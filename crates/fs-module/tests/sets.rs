//! Rule 23, offer or declare away: `check_sets` over what a kind declares, and the reader of `"kinds"`.

mod support;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::KindKey;
use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use fs_kernel_module::{Access, CommandKind, DeclaredCommand, DeclaredKind, check_sets};
use support::read_kinds;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

fn kk(text: &str) -> KindKey {
    KindKey::parse(text).expect("a kind key")
}

fn command(key: &str, access: &str, revert: Option<&str>) -> DeclaredCommand {
    let mut c = DeclaredCommand::new(ck(key), CommandKind::Record);
    c.access = Some(Access::from_word(access));
    c.revert = revert.map(ck);
    c
}

/// A kind `task` in `records`: three writes of its own, the three reads declared away or offered.
fn base() -> (DeclaredKind, Vec<DeclaredCommand>) {
    let kind = DeclaredKind::new(kk("task")).with_set("records", 1);
    let commands = vec![
        command("task.create", "write", None),
        command("task.update", "write", None),
        command("task.delete", "delete", None),
        command("task.get", "read", None),
        command("task.list", "read", None),
        command("task.search", "read", None),
    ];
    (kind, commands)
}

fn codes(kinds: &[DeclaredKind], commands: &[DeclaredCommand]) -> Vec<String> {
    check_sets(kinds, commands, &FunctionSets::shipped())
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_kind_that_offers_every_function_keeps_the_rule() {
    let (kind, commands) = base();
    assert_eq!(codes(&[kind], &commands), Vec::<String>::new());
}

#[test]
fn a_missing_function_is_red_until_it_is_declared_away_with_a_reason() {
    let (kind, mut commands) = base();
    commands.retain(|c| c.key.as_str() != "task.search");
    assert_eq!(
        codes(std::slice::from_ref(&kind), &commands),
        ["set-function-neither: task.search"]
    );
    let away = kind.clone().without("search", "task.absent.search");
    assert_eq!(codes(&[away], &commands), Vec::<String>::new());
    let silent = kind.without("search", " ");
    assert_eq!(
        codes(&[silent], &commands),
        ["set-absent-no-reason: task.search"]
    );
}

#[test]
fn offered_and_declared_away_at_once_is_red_and_so_is_declaring_away_what_no_set_has() {
    let (kind, commands) = base();
    let both = kind.clone().without("search", "r");
    assert_eq!(
        codes(&[both], &commands),
        ["set-function-both: task.search"]
    );
    let stray = kind.without("fly", "r");
    assert_eq!(codes(&[stray], &commands), ["set-absent-unknown: task.fly"]);
}

#[test]
fn the_access_of_a_function_is_the_one_of_the_set() {
    let (kind, mut commands) = base();
    commands[2] = command("task.delete", "write", None);
    assert_eq!(
        codes(std::slice::from_ref(&kind), &commands),
        ["set-function-access: task.delete"]
    );
    commands[2] = DeclaredCommand::new(ck("task.delete"), CommandKind::Record);
    assert_eq!(
        codes(&[kind], &commands),
        ["set-function-access: task.delete"]
    );
}

#[test]
fn in_the_trash_delete_names_restore_and_outside_it_need_not() {
    let (_, mut commands) = base();
    let kind = DeclaredKind::new(kk("task"))
        .with_set("records", 1)
        .with_set("records.trash", 1);
    commands.push(command("task.restore", "write", Some("task.delete")));
    commands.push(command("task.purge", "delete", None));
    assert_eq!(
        codes(std::slice::from_ref(&kind), &commands),
        ["set-function-revert: task.delete"]
    );
    commands[2] = command("task.delete", "delete", Some("task.restore"));
    assert_eq!(
        codes(std::slice::from_ref(&kind), &commands),
        Vec::<String>::new()
    );
    // The order in which the sets are named does not matter: the trash is the nearer statement.
    let turned = DeclaredKind::new(kk("task"))
        .with_set("records.trash", 1)
        .with_set("records", 1);
    commands[2] = command("task.delete", "delete", None);
    assert_eq!(
        codes(&[turned], &commands),
        ["set-function-revert: task.delete"]
    );
}

#[test]
fn an_unknown_set_or_a_version_the_list_does_not_have_is_red() {
    let (_, commands) = base();
    let unknown = DeclaredKind::new(kk("task")).with_set("flying", 1);
    assert_eq!(codes(&[unknown], &commands), ["set-unknown: task: flying"]);
    for version in [0, 99] {
        let kind = DeclaredKind::new(kk("task")).with_set("records", version);
        assert_eq!(
            codes(&[kind], &commands),
            ["set-version-unknown: task: records"]
        );
    }
}

#[test]
fn an_own_command_may_not_use_a_function_word_with_another_access() {
    let (kind, mut commands) = base();
    commands.push(command("task.purge", "write", None));
    commands.push(command("task.claim", "write", None));
    commands.push(command("board.purge", "write", None));
    assert_eq!(
        codes(&[kind], &commands),
        ["set-word-other-access: task.purge"]
    );
}

#[test]
fn a_module_without_kinds_declares_nothing_and_the_reader_is_strict() {
    assert_eq!(read_kinds(r#"{ "commands": [] }"#).unwrap(), Vec::new());
    let json = r#"{ "kinds": [ { "kind": "task",
        "sets": [ { "set": "records", "version": 1 } ],
        "absent": [ { "function": "search", "reason": "task.absent.search" } ] } ] }"#;
    let kinds = read_kinds(json).unwrap();
    assert_eq!(
        kinds,
        [DeclaredKind::new(kk("task"))
            .with_set("records", 1)
            .without("search", "task.absent.search")]
    );
    assert!(read_kinds(r#"{ "kinds": [ { "sets": [] } ] }"#).is_err());
    assert!(
        read_kinds(
            r#"{ "kinds": [ { "kind": "a", "sets": [ { "set": "records", "version": 1.5 } ] } ] }"#
        )
        .is_err()
    );
    assert!(
        read_kinds(r#"{ "kinds": [ { "kind": "a", "absent": [ { "reason": "r" } ] } ] }"#).is_err()
    );
    assert!(read_kinds("no json").is_err());
    let future = r#"{ "kinds": [ { "kind": "task", "new-field": 1 } ] }"#;
    assert_eq!(read_kinds(future).unwrap_err().code, "catalog-unknown-key");
}

#[test]
fn two_joined_sets_that_state_one_word_without_including_one_another_are_red() {
    let (_, commands) = base();
    for kind in [
        DeclaredKind::new(kk("task"))
            .with_set("records", 1)
            .with_set("values", 1),
        DeclaredKind::new(kk("task"))
            .with_set("values", 1)
            .with_set("records", 1),
    ] {
        let found = codes(&[kind], &commands);
        assert!(
            found.contains(&"set-word-ambiguous: task.get".to_owned()),
            "{found:?}"
        );
    }
}

#[test]
fn the_trash_wins_over_the_base_also_when_another_family_brings_the_base_first() {
    let (_, mut commands) = base();
    commands.push(command("task.restore", "write", Some("task.delete")));
    commands.push(command("task.purge", "delete", None));
    commands.push(command("task.versions", "read", None));
    commands.push(command("task.revert", "write", None));
    for kind in [
        DeclaredKind::new(kk("task"))
            .with_set("records.versions", 1)
            .with_set("records.trash", 1),
        DeclaredKind::new(kk("task"))
            .with_set("records.trash", 1)
            .with_set("records.versions", 1),
    ] {
        assert_eq!(
            codes(&[kind], &commands),
            ["set-function-revert: task.delete"]
        );
    }
}
