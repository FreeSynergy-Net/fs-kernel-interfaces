//! Rows of the private file.
//!
//! Pattern: Specification rows - one test per rule of the place (links, bits, links count, bound, atomic write, remove).

use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, symlink};

use super::*;

fn setup() -> (tempfile::TempDir, Anchor) {
    let dir = tempfile::tempdir().expect("a folder");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("mode");
    let anchor = Anchor::new(dir.path()).expect("absolute");
    (dir, anchor)
}

fn owner(anchor: &Anchor) -> PrivateFile {
    private_file(anchor, Path::new("freesynergy/installation-owner")).expect("plain parts")
}

#[test]
fn a_write_makes_the_folders_0700_and_the_file_0600_and_a_read_gives_it_back() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    assert_eq!(place.read(), Err(PrivateFileRefusal::Missing));
    assert_eq!(place.write(b"uuid\n"), Ok(Written::Changed));
    let mode = |p: &Path| fs::metadata(p).expect("meta").permissions().mode() & 0o777;
    assert_eq!(mode(&dir.path().join("freesynergy")), 0o700);
    assert_eq!(
        mode(&dir.path().join("freesynergy/installation-owner")),
        0o600
    );
    assert_eq!(place.read().expect("reads"), b"uuid\n");
    let leftovers = fs::read_dir(dir.path().join("freesynergy"))
        .expect("dir")
        .count();
    assert_eq!(leftovers, 1, "no temporary file stays");
}

#[test]
fn writing_the_same_content_again_changes_nothing_and_other_content_replaces() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    place.write(b"one").expect("first");
    let file = dir.path().join("freesynergy/installation-owner");
    let before = fs::metadata(&file).expect("meta");
    assert_eq!(place.write(b"one"), Ok(Written::Unchanged));
    let after = fs::metadata(&file).expect("meta");
    assert_eq!(before.ino(), after.ino(), "the file was not replaced");
    assert_eq!(place.write(b"two"), Ok(Written::Changed));
    assert_eq!(place.read().expect("reads"), b"two");
}

#[test]
fn a_link_at_any_step_is_refused() {
    let (dir, anchor) = setup();
    let real = dir.path().join("real");
    fs::create_dir(&real).expect("dir");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o700)).expect("mode");
    symlink(&real, dir.path().join("freesynergy")).expect("link");
    let place = owner(&anchor);
    assert_eq!(place.read(), Err(PrivateFileRefusal::NotAPlainFolder));
    assert_eq!(place.write(b"x"), Err(PrivateFileRefusal::NotAPlainFolder));
    assert!(
        fs::read_dir(&real).expect("dir").next().is_none(),
        "nothing written through the link"
    );
    // a link at the end
    let (dir, anchor) = setup();
    let target = dir.path().join("target");
    fs::write(&target, b"x").expect("file");
    fs::create_dir(dir.path().join("freesynergy")).expect("dir");
    fs::set_permissions(
        dir.path().join("freesynergy"),
        fs::Permissions::from_mode(0o700),
    )
    .expect("mode");
    symlink(&target, dir.path().join("freesynergy/installation-owner")).expect("link");
    let place = owner(&anchor);
    assert_eq!(place.read(), Err(PrivateFileRefusal::NotARegularFile));
    assert_eq!(place.write(b"y"), Err(PrivateFileRefusal::NotARegularFile));
    assert_eq!(fs::read(&target).expect("read"), b"x");
    // the anchor itself a link
    let (outer, _) = setup();
    let link = outer.path().join("anchor-link");
    symlink(dir.path(), &link).expect("link");
    let via = Anchor::new(&link).expect("absolute");
    assert_eq!(owner(&via).read(), Err(PrivateFileRefusal::NotAPlainFolder));
}

#[test]
fn a_hard_linked_file_the_wrong_bits_and_a_shared_folder_are_refused() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    place.write(b"x").expect("write");
    let file = dir.path().join("freesynergy/installation-owner");
    fs::hard_link(&file, dir.path().join("other")).expect("link");
    assert_eq!(place.read(), Err(PrivateFileRefusal::MoreLinks));
    assert_eq!(place.write(b"y"), Err(PrivateFileRefusal::MoreLinks));
    fs::remove_file(dir.path().join("other")).expect("rm");
    for mode in [0o640, 0o604, 0o644] {
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("mode");
        assert_eq!(
            place.read(),
            Err(PrivateFileRefusal::OpenToOthers),
            "{mode:o}"
        );
    }
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode");
    assert!(place.read().is_ok());
    fs::set_permissions(
        dir.path().join("freesynergy"),
        fs::Permissions::from_mode(0o770),
    )
    .expect("mode");
    assert_eq!(place.read(), Err(PrivateFileRefusal::NotAPlainFolder));
    fs::set_permissions(
        dir.path().join("freesynergy"),
        fs::Permissions::from_mode(0o700),
    )
    .expect("mode");
    // a FIFO is no regular file, and opening it does not block
    fs::remove_file(&file).expect("rm");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&file)
            .status()
            .expect("mkfifo")
            .success()
    );
    assert_eq!(place.read(), Err(PrivateFileRefusal::NotARegularFile));
}

#[test]
fn a_file_larger_than_the_bound_is_refused_on_read_and_on_write() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    assert_eq!(
        place.write(&vec![b'a'; MAX_PRIVATE_FILE + 1]),
        Err(PrivateFileRefusal::TooLarge)
    );
    assert_eq!(
        place.write(&vec![b'a'; MAX_PRIVATE_FILE]),
        Ok(Written::Changed)
    );
    let file = dir.path().join("freesynergy/installation-owner");
    fs::write(&file, vec![b'a'; MAX_PRIVATE_FILE + 1]).expect("big");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode");
    assert_eq!(place.read(), Err(PrivateFileRefusal::TooLarge));
}

#[test]
fn a_stale_temporary_file_never_blocks_a_write_and_an_oversized_old_file_is_replaced() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    place.write(b"x").expect("write");
    let folder = dir.path().join("freesynergy");
    for stale in [
        format!(".installation-owner.tmp-{}", std::process::id()),
        ".installation-owner.tmp-1".to_owned(),
    ] {
        fs::write(folder.join(stale), b"old").expect("stale");
    }
    assert_eq!(place.write(b"y"), Ok(Written::Changed));
    let file = folder.join("installation-owner");
    fs::write(&file, vec![b'a'; MAX_PRIVATE_FILE + 10]).expect("big");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode");
    assert_eq!(place.write(b"z"), Ok(Written::Changed));
    assert_eq!(place.read().expect("reads"), b"z");
}

#[test]
fn remove_says_whether_it_removed_and_never_follows_a_link() {
    let (dir, anchor) = setup();
    let place = owner(&anchor);
    assert_eq!(place.remove(), Ok(false), "nothing there");
    place.write(b"x").expect("write");
    assert_eq!(place.remove(), Ok(true));
    assert_eq!(place.read(), Err(PrivateFileRefusal::Missing));
    let target = dir.path().join("target");
    fs::write(&target, b"x").expect("file");
    symlink(&target, dir.path().join("freesynergy/installation-owner")).expect("link");
    assert_eq!(place.remove(), Ok(true), "the link goes");
    assert!(target.exists(), "its target stays");
}

#[test]
fn only_plain_relative_parts_make_a_place() {
    let (_dir, anchor) = setup();
    for bad in ["", "/abs", "../x", "a/../b", "./a"] {
        assert!(private_file(&anchor, Path::new(bad)).is_err(), "{bad:?}");
    }
    assert!(private_file(&anchor, Path::new("a/b")).is_ok());
}
