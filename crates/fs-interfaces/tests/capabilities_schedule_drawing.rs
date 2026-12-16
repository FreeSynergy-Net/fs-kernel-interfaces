//! The capability list (ADR 0068): the keys of 0.7.9 (`schedule.set`, `schedule.off`, `drawing`).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_schedule_commands_are_on_the_list_as_planned() {
    for (constant, key) in [
        (name::SCHEDULE_SET, "schedule.set"),
        (name::SCHEDULE_OFF, "schedule.off"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_drawing_topic_is_on_the_list_as_stable() {
    assert!(capabilities::is_known("drawing"));
    assert!(!capabilities::is_planned("drawing"));
}
