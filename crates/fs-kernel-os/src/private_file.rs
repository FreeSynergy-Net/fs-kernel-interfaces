//! A small private file of the person below one of the person's places (the interim owner file is the first user).
//!
//! Pattern: Value Object (parse, don't validate) + Factory function. A [`PrivateFile`] is made only by [`private_file`] from an anchor and a
//! RELATIVE name (plain parts only). Every call walks from the anchor down by file handles (`openat` with `O_NOFOLLOW`, never a path looked
//! up again), so a link at ANY step is refused, and reads the facts of what it OPENED: a folder owned by this user and not writable by group
//! or others, a regular file with ONE link, owned by this user, with no group or other bits. The content is bounded by
//! [`MAX_PRIVATE_FILE`]. It needs no family object: it is a kernel call over an anchor.
//!
//! THE ANCHOR MUST COME FROM THE PROVED PLACES WALK (card K12): the components of the anchor's own path are followed (a link above it is not seen); only the
//! anchor itself and everything below it are checked. No caller builds an anchor by hand.
//!
//! HONEST LIMIT: the same user can always change his own files (the same-user limit of this layer); the call proves the file is plain and
//! private, not that its content is true. Where this system has no reader of the facts (not unix) every call refuses.

use std::path::{Component, Path, PathBuf};

use crate::Anchor;

/// The most bytes a private file may hold, read or written.
pub const MAX_PRIVATE_FILE: usize = 4096;

/// Pattern: Result Object - why a private file was not read, written or removed. The host maps `Missing` and the rest apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrivateFileRefusal {
    /// The file (or a folder on the way) is not there.
    Missing,
    /// A folder on the way is a link, not a folder, not owned by this user, or writable by group or others.
    NotAPlainFolder,
    /// The file is a link, a FIFO or no regular file.
    NotARegularFile,
    /// The file has another hard link.
    MoreLinks,
    /// The file is owned by somebody else.
    NotOwnedByUs,
    /// The file is open to group or others.
    OpenToOthers,
    /// The content is larger than [`MAX_PRIVATE_FILE`].
    TooLarge,
    /// The system said no for another reason.
    Unreadable,
    /// This system has no reader of the facts yet: nothing is read, written or removed.
    Unsupported,
}

/// What a write did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Written {
    /// The file was made or its content changed.
    Changed,
    /// The same content was there already: nothing was touched.
    Unchanged,
}

/// A private file of a place; made only by [`private_file`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateFile {
    anchor: PathBuf,
    parts: Vec<String>,
}

/// Parses the place `anchor`/`relative`: `relative` holds plain, non-empty parts only (no root, no `.`, no `..`, no empty part, no part
/// that is not text). The last part is the file, the others are the folders.
///
/// # Errors
/// [`PrivateFileRefusal::NotAPlainFolder`] when `relative` is empty or holds anything but plain parts.
pub fn private_file(anchor: &Anchor, relative: &Path) -> Result<PrivateFile, PrivateFileRefusal> {
    let mut parts = Vec::new();
    for part in relative.components() {
        match part {
            Component::Normal(text) => parts.push(
                text.to_str()
                    .filter(|t| !t.is_empty())
                    .ok_or(PrivateFileRefusal::NotAPlainFolder)?
                    .to_owned(),
            ),
            _ => return Err(PrivateFileRefusal::NotAPlainFolder),
        }
    }
    if parts.is_empty() {
        return Err(PrivateFileRefusal::NotAPlainFolder);
    }
    Ok(PrivateFile {
        anchor: anchor.path().to_path_buf(),
        parts,
    })
}

impl PrivateFile {
    /// The path as text for messages (never used to open anything).
    #[must_use]
    pub fn display_path(&self) -> PathBuf {
        let mut path = self.anchor.clone();
        path.extend(&self.parts);
        path
    }

    /// Reads the file: at most [`MAX_PRIVATE_FILE`] bytes.
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn read(&self) -> Result<Vec<u8>, PrivateFileRefusal> {
        imp::read(self)
    }

    /// Writes `bytes` (at most [`MAX_PRIVATE_FILE`]): the folders are made 0700 by the kernel, the file is written to a temporary file of the
    /// same folder (0600) and renamed over the name. The same content again changes nothing. An existing file that is not plain is refused,
    /// never replaced.
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn write(&self, bytes: &[u8]) -> Result<Written, PrivateFileRefusal> {
        if bytes.len() > MAX_PRIVATE_FILE {
            return Err(PrivateFileRefusal::TooLarge);
        }
        imp::write(self, bytes)
    }

    /// Removes the file; `Ok(false)` when it was not there. A link is removed as a link (never followed).
    ///
    /// # Errors
    /// The first check that does not hold, as a [`PrivateFileRefusal`].
    pub fn remove(&self) -> Result<bool, PrivateFileRefusal> {
        imp::remove(self)
    }
}

#[cfg(unix)]
mod imp {
    use std::fs::File;
    use std::io::{Read as _, Write as _};
    use std::os::fd::AsFd;
    use std::os::unix::fs::MetadataExt as _;

    use rustix::fs::{Mode, OFlags, openat};
    use rustix::io::Errno;

    use super::{MAX_PRIVATE_FILE, PrivateFile, PrivateFileRefusal as R, Written};

    fn me() -> u32 {
        rustix::process::geteuid().as_raw()
    }

    /// Checks the facts of an OPEN folder.
    fn check_folder(dir: &File) -> Result<(), R> {
        let meta = dir.metadata().map_err(|_| R::Unreadable)?;
        if !meta.is_dir() || meta.mode() & 0o022 != 0 || meta.uid() != me() {
            return Err(R::NotAPlainFolder);
        }
        Ok(())
    }

    /// Checks the facts of an OPEN file.
    fn check_file(file: &File) -> Result<(), R> {
        let meta = file.metadata().map_err(|_| R::Unreadable)?;
        if !meta.is_file() {
            return Err(R::NotARegularFile);
        }
        if meta.nlink() != 1 {
            return Err(R::MoreLinks);
        }
        if meta.uid() != me() {
            return Err(R::NotOwnedByUs);
        }
        if meta.mode() & 0o077 != 0 {
            return Err(R::OpenToOthers);
        }
        Ok(())
    }

    fn open_folder(from: &impl AsFd, name: &str) -> Result<File, R> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        match openat(from, name, flags, Mode::empty()) {
            Ok(fd) => {
                let dir = File::from(fd);
                check_folder(&dir)?;
                Ok(dir)
            }
            Err(Errno::NOENT) => Err(R::Missing),
            // a link, or something that is no folder, stands in its place
            Err(Errno::LOOP | Errno::NOTDIR) => Err(R::NotAPlainFolder),
            Err(_) => Err(R::Unreadable),
        }
    }

    fn open_anchor(path: &std::path::Path) -> Result<File, R> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        match openat(rustix::fs::CWD, path, flags, Mode::empty()) {
            Ok(fd) => {
                let dir = File::from(fd);
                check_folder(&dir)?;
                Ok(dir)
            }
            Err(Errno::NOENT) => Err(R::Missing),
            Err(Errno::LOOP | Errno::NOTDIR) => Err(R::NotAPlainFolder),
            Err(_) => Err(R::Unreadable),
        }
    }

    /// Walks the folders of `place`; with `make`, a missing folder is made 0700 first.
    fn walk(place: &PrivateFile, make: bool) -> Result<File, R> {
        let mut dir = open_anchor(&place.anchor)?;
        for name in &place.parts[..place.parts.len() - 1] {
            let next = match open_folder(&dir, name) {
                Err(R::Missing) if make => {
                    match rustix::fs::mkdirat(&dir, name.as_str(), Mode::RWXU) {
                        Ok(()) | Err(Errno::EXIST) => {}
                        Err(_) => return Err(R::Unreadable),
                    }
                    open_folder(&dir, name)?
                }
                other => other?,
            };
            dir = next;
        }
        Ok(dir)
    }

    fn open_file(dir: &File, name: &str) -> Result<File, R> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        match openat(dir, name, flags, Mode::empty()) {
            Ok(fd) => {
                let file = File::from(fd);
                check_file(&file)?;
                Ok(file)
            }
            Err(Errno::NOENT) => Err(R::Missing),
            Err(Errno::LOOP) => Err(R::NotARegularFile),
            Err(_) => Err(R::Unreadable),
        }
    }

    fn read_bounded(file: &mut File) -> Result<Vec<u8>, R> {
        let mut bytes = Vec::new();
        file.take(MAX_PRIVATE_FILE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| R::Unreadable)?;
        if bytes.len() > MAX_PRIVATE_FILE {
            return Err(R::TooLarge);
        }
        Ok(bytes)
    }

    pub(super) fn read(place: &PrivateFile) -> Result<Vec<u8>, R> {
        let dir = walk(place, false)?;
        let mut file = open_file(&dir, name_of(place))?;
        read_bounded(&mut file)
    }

    fn name_of(place: &PrivateFile) -> &str {
        place.parts.last().map_or("", String::as_str)
    }

    pub(super) fn write(place: &PrivateFile, bytes: &[u8]) -> Result<Written, R> {
        let dir = walk(place, true)?;
        let name = name_of(place);
        match open_file(&dir, name) {
            Ok(mut existing) => {
                // A plain file that is too large to be ours is replaced like one with other content (never a stuck write).
                match read_bounded(&mut existing) {
                    Ok(old) if old == bytes => return Ok(Written::Unchanged),
                    Ok(_) | Err(R::TooLarge) => {}
                    Err(other) => return Err(other),
                }
            }
            Err(R::Missing) => {}
            Err(other) => return Err(other),
        }
        // A temporary file of the SAME folder (exclusive, no link followed, a fresh name each try), then the rename: a reader sees the old
        // or the new content. The folder is synced after the rename so the new name survives a crash.
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut attempt = 0_u32;
        let (temporary, fd) = loop {
            let temporary = temporary_name(name, attempt);
            match openat(&dir, temporary.as_str(), flags, Mode::RUSR | Mode::WUSR) {
                Ok(fd) => break (temporary, fd),
                Err(Errno::EXIST) if attempt < 16 => attempt += 1,
                Err(_) => return Err(R::Unreadable),
            }
        };
        let mut file = File::from(fd);
        let done = file
            .write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| R::Unreadable)
            .and_then(|()| {
                rustix::fs::renameat(&dir, temporary.as_str(), &dir, name)
                    .map_err(|_| R::Unreadable)
            })
            .and_then(|()| dir.sync_all().map_err(|_| R::Unreadable));
        if done.is_err() {
            let _ = rustix::fs::unlinkat(&dir, temporary.as_str(), rustix::fs::AtFlags::empty());
        }
        done.map(|()| Written::Changed)
    }

    /// A temporary name that a crash plus a reused pid cannot block: pid, the clock and a counter (a name that exists is skipped by the caller).
    fn temporary_name(name: &str, attempt: u32) -> String {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!(
            ".{name}.tmp-{}-{nanos:x}-{count:x}-{attempt}",
            std::process::id()
        )
    }

    pub(super) fn remove(place: &PrivateFile) -> Result<bool, R> {
        let dir = match walk(place, false) {
            Ok(dir) => dir,
            Err(R::Missing) => return Ok(false),
            Err(other) => return Err(other),
        };
        match rustix::fs::unlinkat(&dir, name_of(place), rustix::fs::AtFlags::empty()) {
            Ok(()) => Ok(true),
            Err(Errno::NOENT) => Ok(false),
            Err(Errno::ISDIR | Errno::PERM) => Err(R::NotARegularFile),
            Err(_) => Err(R::Unreadable),
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use super::{PrivateFile, PrivateFileRefusal as R, Written};

    pub(super) fn read(_: &PrivateFile) -> Result<Vec<u8>, R> {
        Err(R::Unsupported)
    }
    pub(super) fn write(_: &PrivateFile, _: &[u8]) -> Result<Written, R> {
        Err(R::Unsupported)
    }
    pub(super) fn remove(_: &PrivateFile) -> Result<bool, R> {
        Err(R::Unsupported)
    }
}

#[cfg(all(test, unix))]
mod tests {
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
}
