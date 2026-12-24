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
mod tests;
