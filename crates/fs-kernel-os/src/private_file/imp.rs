//! The unix reader of the private file: the walk by handles, the checks of the open handle and the atomic write.
//!
//! Pattern: Strategy (per platform) - the unix implementation behind `PrivateFile`; the other targets refuse in `private_file.rs`.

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
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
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
            rustix::fs::renameat(&dir, temporary.as_str(), &dir, name).map_err(|_| R::Unreadable)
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
