//! Kit rows BD1-BD6: the blob ceiling a command declares (`blob = { max_bytes, deadline }`), read from the sheet and cut at the door.

mod support;
use std::time::Duration;
use support::read_commands;

use fs_kernel_interfaces::module::DoorBlobLimits;
use fs_kernel_module::{CommandKind, DeclaredCommand, declaration_within};
use fs_kernel_storage::ByteCount;

fn door() -> DoorBlobLimits {
    DoorBlobLimits::new(ByteCount::new(1_000), Duration::from_secs(60))
}

fn sheet(blob: &str) -> String {
    format!(
        r#"{{ "commands": [ {{ "capability": "photo.add", "object": "Photo", "activity": "Create"{blob} }} ] }}"#
    )
}

fn read(blob: &str) -> Result<Vec<DeclaredCommand>, fs_kernel_module::CatalogProblem> {
    read_commands(&sheet(blob), |_| CommandKind::default())
}

fn limits_of(blob: &str) -> (ByteCount, Duration) {
    let cmds = read(blob).expect("reads");
    let declared = declaration_within(&cmds, &door()).expect("kept");
    declared
        .get("photo.add")
        .expect("declared")
        .blob_limits(&door())
}

#[test]
fn bd1_a_declaration_below_the_door_wins() {
    let blob = r#", "blob": { "max_bytes": 100, "deadline": 5 }"#;
    assert_eq!(
        limits_of(blob),
        (ByteCount::new(100), Duration::from_secs(5))
    );
}

#[test]
fn bd2_a_declaration_above_the_door_is_refused_at_sheet_read() {
    for blob in [
        r#", "blob": { "max_bytes": 1001, "deadline": 5 }"#,
        r#", "blob": { "max_bytes": 100, "deadline": 61 }"#,
    ] {
        let cmds = read(blob).expect("reads");
        let refused = declaration_within(&cmds, &door()).expect_err("above the door");
        assert!(format!("{refused:?}").contains("photo.add"), "{refused:?}");
    }
}

#[test]
fn bd3_no_declaration_keeps_the_door_wide_limits() {
    assert_eq!(
        limits_of(""),
        (ByteCount::new(1_000), Duration::from_secs(60))
    );
}

#[test]
fn bd4_zero_bytes_or_zero_deadline_is_refused() {
    for blob in [
        r#", "blob": { "max_bytes": 0, "deadline": 5 }"#,
        r#", "blob": { "max_bytes": 100, "deadline": 0 }"#,
    ] {
        assert!(read(blob).is_err(), "{blob}");
    }
}

#[test]
fn bd5_a_command_without_blob_is_not_refused_bytes() {
    let cmds = read("").expect("reads");
    let declared = declaration_within(&cmds, &door()).expect("kept");
    let facts = declared.get("photo.add").expect("declared");
    assert!(facts.blob().is_none());
    assert!(facts.blob_limits(&door()).0.get() > 0);
}

#[test]
fn bd6_a_blob_of_the_wrong_shape_refuses_the_file() {
    for blob in [
        r#", "blob": true"#,
        r#", "blob": { "max_bytes": 100 }"#,
        r#", "blob": { "max_bytes": "big", "deadline": 5 }"#,
        r#", "blob": { "max_bytes": 100, "deadline": -1 }"#,
    ] {
        assert!(read(blob).is_err(), "{blob}");
    }
}
