//! Rows of the allow floor of a proof.
//!
//! Pattern: Specification rows - the floor holds only the system places and the one person folder.

use std::path::Path;

use super::{Floor, SYSTEM_FLOOR};

#[test]
fn the_floor_holds_only_the_system_places_and_the_one_person_folder() {
    let person = Path::new("/home/anna/.local/share/freesynergy/programs");
    let floor = Floor {
        system: SYSTEM_FLOOR,
        person: Some(person),
    };
    if cfg!(any(target_os = "linux", target_os = "android")) {
        assert!(floor.holds(Path::new("/usr/bin/true")));
        assert!(floor.holds(Path::new("/opt/fs/starter/x")));
    }
    assert!(floor.holds(&person.join("tool")));
    // a user-owned 0755 file anywhere else in the home is no program of ours
    assert!(!floor.holds(Path::new("/home/anna/Downloads/x")));
    assert!(!floor.holds(Path::new("/home/anna/.local/share/freesynergy/other/x")));
    assert!(!floor.holds(Path::new("/home/anna")));
}
