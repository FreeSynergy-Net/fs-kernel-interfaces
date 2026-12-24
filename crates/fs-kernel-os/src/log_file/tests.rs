//! Rows of the log file.
//!
//! Pattern: Specification rows - one test per rule of the place and of the open handle (a link, a shared folder, a FIFO, a hard link, open bits).

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use fs_kernel_types::contract_name::CheckedName as _;

use super::*;
use crate::{Anchor, PersonAnchors, SystemAnchors};

struct Home(PathBuf);

impl Places for Home {
    fn system(&self) -> &SystemAnchors {
        unreachable!("the log rows do not ask the system anchors")
    }
    fn person(&self, _: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal> {
        let anchor = || Anchor::new(self.0.clone()).expect("absolute");
        Ok(PersonAnchors {
            data: anchor(),
            runtime: anchor(),
            config: anchor(),
            state: anchor(),
        })
    }
}

fn setup() -> (tempfile::TempDir, Home, SessionPerson) {
    let dir = tempfile::tempdir().expect("a folder");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("mode");
    let home = Home(dir.path().to_path_buf());
    (dir, home, SessionPerson::parse("anna").expect("a name"))
}

#[test]
fn a_log_in_a_plain_folder_of_the_person_is_opened_for_appending_with_mode_0600() {
    let (dir, home, anna) = setup();
    let file = log_file(&home, &anna, &dir.path().join("module.log")).expect("a plain place");
    let mut handle = file.open_append().expect("opens");
    std::io::Write::write_all(&mut handle, b"one\n").expect("write");
    drop(handle);
    let mode = fs::metadata(file.path())
        .expect("meta")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    let mut again = file.open_append().expect("opens again");
    std::io::Write::write_all(&mut again, b"two\n").expect("append");
    assert_eq!(fs::read_to_string(file.path()).expect("read"), "one\ntwo\n");
}

#[test]
fn a_link_at_the_end_is_never_followed() {
    let (dir, home, anna) = setup();
    let target = dir.path().join("target");
    fs::write(&target, b"x").expect("file");
    let link = dir.path().join("module.log");
    symlink(&target, &link).expect("link");
    let file = log_file(&home, &anna, &link).expect("the folder is plain");
    assert!(file.open_append().is_err(), "O_NOFOLLOW refuses the link");
    assert_eq!(
        fs::read_to_string(&target).expect("read"),
        "x",
        "nothing was written through it"
    );
}

#[test]
fn a_link_or_a_shared_folder_on_the_way_and_a_place_outside_are_refused() {
    let (dir, home, anna) = setup();
    let real = dir.path().join("real");
    fs::create_dir(&real).expect("dir");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o700)).expect("mode");
    symlink(&real, dir.path().join("via")).expect("link");
    assert_eq!(
        log_file(&home, &anna, &dir.path().join("via/x.log")),
        Err(PlaceRefusal::LinkOnTheWay)
    );
    let shared = dir.path().join("shared");
    fs::create_dir(&shared).expect("dir");
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).expect("mode");
    assert_eq!(
        log_file(&home, &anna, &shared.join("x.log")),
        Err(PlaceRefusal::WritableByOthers)
    );
    assert_eq!(
        log_file(&home, &anna, Path::new("/var/log/x.log")),
        Err(PlaceRefusal::Outside)
    );
    assert_eq!(
        log_file(&home, &anna, Path::new("relative.log")),
        Err(PlaceRefusal::NotAbsolute)
    );
    assert_eq!(
        log_file(&home, &anna, &dir.path().join("../escape.log")),
        Err(PlaceRefusal::Outside)
    );
}

#[test]
fn a_log_below_the_state_place_is_proved_and_one_beside_it_is_not() {
    struct Split(PathBuf, PathBuf);
    impl Places for Split {
        fn system(&self) -> &SystemAnchors {
            unreachable!("not asked")
        }
        fn person(&self, _: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal> {
            let a = |p: &PathBuf| Anchor::new(p.clone()).expect("absolute");
            Ok(PersonAnchors {
                data: a(&self.0),
                runtime: a(&self.0),
                config: a(&self.0),
                state: a(&self.1),
            })
        }
    }
    let dir = tempfile::tempdir().expect("a folder");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("mode");
    let (data, state) = (dir.path().join("data"), dir.path().join("state"));
    for folder in [&data, &state] {
        fs::create_dir(folder).expect("dir");
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("mode");
    }
    let places = Split(data.clone(), state.clone());
    let anna = SessionPerson::parse("anna").expect("a name");
    assert!(log_file(&places, &anna, &state.join("m.log")).is_ok());
    assert!(log_file(&places, &anna, &data.join("m.log")).is_ok());
    assert_eq!(
        log_file(&places, &anna, &dir.path().join("m.log")),
        Err(PlaceRefusal::Outside)
    );
    assert_eq!(
        log_file(&places, &anna, &state),
        Err(PlaceRefusal::Outside),
        "the place itself is no file"
    );
}

#[test]
fn a_log_that_is_a_fifo_a_shared_hard_link_or_open_to_others_is_refused_without_blocking() {
    use std::process::Command;
    let (dir, home, anna) = setup();
    // a FIFO: opening it must not block, and it is no regular file
    let fifo = dir.path().join("pipe.log");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo")
            .success()
    );
    let file = log_file(&home, &anna, &fifo).expect("the folder is plain");
    assert!(file.open_append().is_err(), "a FIFO is no log");
    // a second hard link to the same file
    let first = dir.path().join("a.log");
    fs::write(&first, b"x").expect("file");
    fs::set_permissions(&first, fs::Permissions::from_mode(0o600)).expect("mode");
    fs::hard_link(&first, dir.path().join("b.log")).expect("link");
    let linked = log_file(&home, &anna, &first).expect("the folder is plain");
    assert!(
        linked.open_append().is_err(),
        "a file with another hard link is refused"
    );
    // an existing file that is readable by others (mode is only set on create)
    let open = dir.path().join("open.log");
    fs::write(&open, b"x").expect("file");
    fs::set_permissions(&open, fs::Permissions::from_mode(0o644)).expect("mode");
    let shared = log_file(&home, &anna, &open).expect("the folder is plain");
    assert!(
        shared.open_append().is_err(),
        "an existing log open to others is refused"
    );
    assert_eq!(
        fs::read_to_string(&open).expect("read"),
        "x",
        "nothing was written"
    );
}
