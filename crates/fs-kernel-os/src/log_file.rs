//! The log file of a started program: the KERNEL opens it, the program only writes into it.
//!
//! Pattern: Value Object (parse, don't validate) + Factory function. A [`LogFile`] is made only by [`log_file`], which proves the
//! folder it lies in the same way a program is proved (every level from the person's data place: no link, not writable by group or
//! others, owned by this user); the file itself is opened by the kernel with append, no link followed at the end (`O_NOFOLLOW`) and
//! mode 0600, and the handle is given to the started program as its output and error. Rotation, header lines and retention stay with the
//! one who owns the file (the starter): the kernel opens the path fresh at every start.

use std::path::{Path, PathBuf};

use crate::{PlaceRefusal, Places, SessionPerson};

/// A log file the kernel proved the place of. Its constructor is crate-private.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogFile {
    path: PathBuf,
}

impl LogFile {
    /// The path of the file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Opens the file for appending: created with mode 0600 when it is not there, a link at the end is refused (never followed).
    ///
    /// # Errors
    /// The file cannot be opened, or the end of the path is a link.
    #[cfg(unix)]
    pub fn open_append(&self) -> std::io::Result<std::fs::File> {
        use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
        // NONBLOCK so that opening a FIFO never blocks; NOFOLLOW so that a link at the end is never followed. The facts of the OPEN handle
        // are then read (never the path again): a regular file, no other hard link, owned by this user, not open to group or others.
        let flags = (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK)
            .bits()
            .cast_signed();
        let file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .custom_flags(flags)
            .open(&self.path)?;
        let meta = file.metadata()?;
        let me = rustix::process::geteuid().as_raw();
        let refuse = |why: &'static str| {
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                why,
            ))
        };
        if !meta.is_file() {
            return refuse("the log is not a regular file");
        }
        if meta.nlink() != 1 {
            return refuse("the log has another hard link");
        }
        if meta.uid() != me {
            return refuse("the log is not owned by this user");
        }
        if meta.mode() & 0o077 != 0 {
            return refuse("the log is open to group or others");
        }
        // Back to blocking writes: the started program inherits this handle as its output.
        rustix::fs::fcntl_setfl(&file, rustix::fs::OFlags::APPEND)?;
        Ok(file)
    }

    /// Where this system has no reader of the facts yet, no log file is opened (fail closed).
    ///
    /// # Errors
    /// Always.
    #[cfg(not(unix))]
    pub fn open_append(&self) -> std::io::Result<std::fs::File> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

/// HONEST LIMIT (card K1 of Advisor3): the walk of the folders and the open of the file are two steps on a path; a process of the SAME user can
/// swap a folder between them. The open reads the facts of the handle (no FIFO, one link, owner, mode), so a swapped FILE is caught; a swapped
/// FOLDER of the same user is the same-user limit of this whole layer (the seat narrows, it does not prove). `O_CLOEXEC` is the default of the open.
///
/// Proves `path` to be a place for the log file of a program of `person`: absolute, no climbing, below the person's state or data place (data of
/// the family) and the folders on the way (from that place down) are plain: no link, not writable by group or others, owned by this user.
///
/// # Errors
/// The first rule that does not hold, as a [`PlaceRefusal`].
pub fn log_file(
    places: &dyn Places,
    person: &SessionPerson,
    path: &Path,
) -> Result<LogFile, PlaceRefusal> {
    use std::path::Component;
    if !path.is_absolute() {
        return Err(PlaceRefusal::NotAbsolute);
    }
    if path
        .components()
        .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(PlaceRefusal::Outside);
    }
    // The log is STATE (XDG): below the person's state place, or below the data place; never anywhere else.
    let anchors = places.person(person)?;
    let place = [&anchors.state, &anchors.data]
        .into_iter()
        .find(|anchor| anchor.holds(path) && path != anchor.path())
        .ok_or(PlaceRefusal::Outside)?;
    let folder = path.parent().ok_or(PlaceRefusal::Outside)?;
    check_folders(folder, place.path())?;
    Ok(LogFile {
        path: path.to_path_buf(),
    })
}

#[cfg(unix)]
fn check_folders(folder: &Path, from: &Path) -> Result<(), PlaceRefusal> {
    use std::os::unix::fs::MetadataExt as _;
    let me = rustix::process::geteuid().as_raw();
    let mut level = PathBuf::new();
    for part in folder.components() {
        level.push(part);
        if !level.starts_with(from) {
            continue;
        }
        let meta = std::fs::symlink_metadata(&level).map_err(|_| PlaceRefusal::Unreadable)?;
        if meta.file_type().is_symlink() {
            return Err(PlaceRefusal::LinkOnTheWay);
        }
        if !meta.is_dir() {
            return Err(PlaceRefusal::Unreadable);
        }
        if meta.mode() & 0o022 != 0 {
            return Err(PlaceRefusal::WritableByOthers);
        }
        if meta.uid() != me {
            return Err(PlaceRefusal::NotOwnedByUs);
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_folders(_: &Path, _: &Path) -> Result<(), PlaceRefusal> {
    Err(PlaceRefusal::Unreadable)
}

#[cfg(all(test, unix))]
mod tests {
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
}
