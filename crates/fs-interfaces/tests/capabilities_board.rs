//! The capability list (ADR 0068): the board module's free-placement keys are on it (own file: tests/capabilities.rs is at the file-size limit).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_board_placement_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::BOARD_PLACE_SET, "board.place.set"),
        (name::BOARD_CONNECTOR_ADD, "board.connector.add"),
        (name::BOARD_CONNECTOR_EDIT, "board.connector.edit"),
        (name::BOARD_CONNECTOR_REMOVE, "board.connector.remove"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_program_topic_whiteboards_is_planned() {
    assert!(capabilities::is_known("whiteboards"));
    assert!(capabilities::is_planned("whiteboards"));
}
