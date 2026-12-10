//! The typed face of what a module declares: a word that is there and bad is an error, never "not declared".

use fs_interfaces::object::{CheckedName, CommandKey, KindKey, KindName};
use fs_module::{CommandKind, DeclaredCommand, DeclaredKind};

#[test]
fn declared_names_come_back_as_objects() {
    let key = CommandKey::parse("task.create").expect("a key");
    let mut command = DeclaredCommand::keyed(&key, CommandKind::default());
    assert_eq!(command.command_key(), Ok(key.clone()));
    assert_eq!(command.revert_key(), Ok(None));
    assert_eq!(command.object_name(), Ok(None));
    command.revert = Some("not a key".into());
    assert!(command.revert_key().is_err());

    let task = KindName::parse("Task").expect("a kind");
    let kind = DeclaredKind::keyed(&KindKey::parse("task").expect("a kind key")).of_object(&task);
    assert_eq!(kind.object_name(), Ok(Some(task)));
    assert!(kind.kind_key().is_ok());
}
