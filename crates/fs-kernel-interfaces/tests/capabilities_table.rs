//! The capability list (ADR 0068): the table module's topic and command keys are on it (own file: tests/capabilities.rs is at the file-size limit).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_table_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("table"));
    assert!(!capabilities::is_planned("table"));
    for (constant, key) in [
        (name::TABLE_RECORD_LIST, "table.record.list"),
        (name::TABLE_RECORD_GET, "table.record.get"),
        (name::TABLE_RECORD_ADD, "table.record.add"),
        (name::TABLE_RECORD_EDIT, "table.record.edit"),
        (name::TABLE_RECORD_DELETE, "table.record.delete"),
        (name::TABLE_KIND_LIST, "table.kind.list"),
        (name::TABLE_KIND_GET, "table.kind.get"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_program_topic_tables_is_planned() {
    assert!(capabilities::is_known("tables"));
    assert!(capabilities::is_planned("tables"));
}
