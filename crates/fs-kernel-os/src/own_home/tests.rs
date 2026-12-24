//! Rows of the home of the own user.
//!
//! Pattern: Specification rows - the passwd reader, root, the walk, the anchors and the environment that is never read.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use super::*;

fn folder(path: &Path, mode: u32) {
    fs::create_dir_all(path).expect("dir");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("mode");
}

fn me() -> u32 {
    rustix::process::geteuid().as_raw()
}

fn passwd_for(home: &Path) -> String {
    format!("anna:x:{}:{}::{}:/bin/sh\n", me(), me(), home.display())
}

#[test]
fn the_home_comes_from_the_user_database_by_uid() {
    let passwd = "root:x:0:0:root:/root:/bin/sh\nanna:x:1000:1000:Anna:/home/anna:/bin/bash\nanna2:x:1000:1000::/home/other:/bin/sh\n";
    assert_eq!(
        passwd_home(passwd, 1000),
        Some("/home/anna".into()),
        "the first entry wins"
    );
    assert_eq!(passwd_home(passwd, 4242), None);
    assert_eq!(
        passwd_home("anna:x:1000:1000::relative:/bin/sh\n", 1000),
        None,
        "a relative home is no home"
    );
    for bad in [
        "/home/anna/../root",
        "/home/./anna",
        "/home/anna/.",
        "/../etc",
    ] {
        assert_eq!(
            passwd_home(&format!("anna:x:1000:1000::{bad}:/bin/sh\n"), 1000),
            None,
            "{bad} has a dot part"
        );
    }
    assert_eq!(
        passwd_home(
            "anna:x:1000:1000::/home/../root:/bin/sh\nanna2:x:1000:1000::/home/anna:/bin/sh\n",
            1000
        ),
        None,
        "a refused first entry never falls through to a later line of the same uid"
    );
    assert_eq!(
        passwd_home(
            "anna:x:1000:1000::relative:/bin/sh\nanna2:x:1000:1000::/home/anna:/bin/sh\n",
            1000
        ),
        None,
        "nor a relative first entry"
    );
    assert!(
        passwd_home("anna:x:1000:1000::/home/.anna:/bin/sh\n", 1000).is_some(),
        "a name that starts with a dot is fine"
    );
}

#[test]
fn root_gets_no_person_places_and_an_unknown_user_none_either() {
    let passwd = "root:x:0:0:root:/root:/bin/sh\n";
    assert_eq!(resolve(passwd, 0), Err(PlaceRefusal::RunningAsRoot));
    assert_eq!(resolve(passwd, 4242), Err(PlaceRefusal::Unreadable));
}

#[test]
fn both_anchors_come_from_the_one_home_below_plain_levels() {
    let dir = tempfile::tempdir().expect("dir");
    folder(dir.path(), 0o700);
    let home = dir.path().join("home");
    folder(&home, 0o700);
    let got = imp::own_home_of(&passwd_for(&home), me(), dir.path()).expect("a plain home");
    assert_eq!(got.path(), home);
    assert_eq!(
        got.state().expect("plain").path(),
        home.join(".local/state")
    );
    assert_eq!(
        got.programs().expect("plain").path(),
        home.join(".local/share/freesynergy/programs")
    );
    // levels that exist are walked: a state folder open to others is refused
    folder(&home.join(".local/state"), 0o777);
    assert_eq!(got.state(), Err(PlaceRefusal::WritableByOthers));
}

#[test]
fn a_link_or_a_shared_level_on_the_way_to_the_home_or_the_anchor_is_refused() {
    let dir = tempfile::tempdir().expect("dir");
    folder(dir.path(), 0o700);
    let real = dir.path().join("real");
    folder(&real, 0o700);
    symlink(&real, dir.path().join("linked")).expect("link");
    assert_eq!(
        imp::own_home_of(&passwd_for(&dir.path().join("linked")), me(), dir.path()),
        Err(PlaceRefusal::LinkOnTheWay)
    );
    let shared = dir.path().join("shared");
    folder(&shared, 0o770);
    assert_eq!(
        imp::own_home_of(&passwd_for(&shared), me(), dir.path()),
        Err(PlaceRefusal::WritableByOthers)
    );
    // a link inside the home, on the way to the anchor
    let home = dir.path().join("h");
    folder(&home, 0o700);
    let got = imp::own_home_of(&passwd_for(&home), me(), dir.path()).expect("plain");
    folder(&real.join("elsewhere"), 0o700);
    symlink(real.join("elsewhere"), home.join(".local")).expect("link");
    assert_eq!(got.state(), Err(PlaceRefusal::LinkOnTheWay));
    assert_eq!(got.programs(), Err(PlaceRefusal::LinkOnTheWay));
}

#[test]
fn a_missing_home_is_unreadable_and_a_missing_anchor_level_is_no_link() {
    let dir = tempfile::tempdir().expect("dir");
    folder(dir.path(), 0o700);
    assert_eq!(
        imp::own_home_of(&passwd_for(&dir.path().join("gone")), me(), dir.path()),
        Err(PlaceRefusal::Unreadable)
    );
    let home = dir.path().join("h");
    folder(&home, 0o700);
    let got = imp::own_home_of(&passwd_for(&home), me(), dir.path()).expect("plain");
    assert!(got.state().is_ok(), "nothing below the home exists yet");
}

/// The child of the next row: prints the answer of the real `own_home` (run only by that row).
#[test]
#[ignore = "run by the environment row as a child process"]
fn print_own_state_anchor() {
    println!(
        "ANSWER:{:?}",
        own_home()
            .and_then(|home| home.state())
            .map(|a| a.path().to_path_buf())
    );
}

#[test]
fn home_and_xdg_state_home_are_ignored() {
    let exe = std::env::current_exe().expect("test binary");
    let run = |home: Option<&str>| {
        let mut command = std::process::Command::new(&exe);
        command.args([
            "--ignored",
            "--exact",
            "own_home::tests::print_own_state_anchor",
            "--nocapture",
        ]);
        if let Some(home) = home {
            command.env("HOME", home).env("XDG_STATE_HOME", home);
        }
        let out = command.output().expect("child");
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("ANSWER:"))
            .expect("an answer")
            .to_owned()
    };
    let plain = run(None);
    assert_eq!(
        plain,
        run(Some("/tmp/somewhere-else")),
        "the environment changes nothing"
    );
    assert!(!plain.contains("somewhere-else"));
}
