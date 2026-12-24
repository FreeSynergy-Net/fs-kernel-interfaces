//! The home of the process's own user, computed by the KERNEL (never by a family, never from the environment).
//!
//! Pattern: Value Object (parse, don't validate) + Factory function. THE one place of the passwd lookup: [`own_home`] reads the home of the
//! euid from the user database, refuses root (no person places for euid 0, never `/root`) and walks every level from the root to the home
//! (no link, not writable by group or others, owned by root or this user). Both trust anchors of the person derive from it and from nothing
//! else: the program folder ([`OwnHome::programs`]) and the state folder ([`OwnHome::state`]). `$HOME`, `$XDG_STATE_HOME` and
//! `Places::person` of a family are never read: an anchor of trust never comes from a family (card K2 of pair 1).
//!
//! Where this system has no reader of the facts (not unix) every call refuses.

use std::path::{Path, PathBuf};

use crate::{Anchor, PlaceRefusal};

/// The ONE folder of a person's own programs, below the home: `<home>/.local/share/freesynergy/programs`.
const PROGRAMS: &str = ".local/share/freesynergy/programs";

/// The person state root (XDG state), below the home: `<home>/.local/state`.
const STATE: &str = ".local/state";

/// The proved home of the process's own user. Made only by [`own_home`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnHome {
    home: PathBuf,
}

impl OwnHome {
    /// The home folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.home
    }

    /// The person STATE root `<home>/.local/state` as an anchor: every level that exists below the home is walked too (a level that is
    /// not there yet is no link to follow; the write of a private file reports it as missing).
    ///
    /// # Errors
    /// The first level that breaks a rule, as a [`PlaceRefusal`].
    pub fn state(&self) -> Result<Anchor, PlaceRefusal> {
        self.anchor(STATE)
    }

    /// The person PROGRAMS root `<home>/.local/share/freesynergy/programs` as an anchor (levels walked as for [`state`](Self::state)).
    ///
    /// # Errors
    /// The first level that breaks a rule, as a [`PlaceRefusal`].
    pub fn programs(&self) -> Result<Anchor, PlaceRefusal> {
        self.anchor(PROGRAMS)
    }

    fn anchor(&self, below: &str) -> Result<Anchor, PlaceRefusal> {
        let path = self.home.join(below);
        imp::walk_existing(&path, &self.home)?;
        Anchor::new(path)
    }
}

/// The home of the process's euid from the user database, proved: euid 0 is refused, and every level from the root to the home is a folder
/// that is no link, not writable by group or others, owned by root or this user.
///
/// # Errors
/// [`PlaceRefusal::RunningAsRoot`], [`PlaceRefusal::Unreadable`] (no database entry, a relative home, or not unix), or the first level that
/// breaks a rule.
pub fn own_home() -> Result<OwnHome, PlaceRefusal> {
    imp::own_home()
}

/// The home of user `uid` in the text of a passwd file (`name:x:uid:gid:gecos:home:shell`); the first entry wins, as in the system.
#[cfg(unix)]
fn passwd_home(passwd: &str, uid: u32) -> Option<PathBuf> {
    let want = uid.to_string();
    // The FIRST entry of the uid decides, good or bad: a refused first entry never falls through to a later line of the same uid.
    let text = passwd.lines().find_map(|line| {
        let mut f = line.split(':');
        let name = f.next()?;
        if name.is_empty() || name.starts_with('#') || f.nth(1)? != want {
            return None;
        }
        Some(f.nth(2))
    })??;
    // `.` and `..` parts (also those that `Path` would fold away) make a home that is not what it says: refused, never normalised.
    if text.split('/').any(|part| part == "." || part == "..") {
        return None;
    }
    let home = PathBuf::from(text);
    home.is_absolute().then_some(home)
}

/// The pure part: the home of `euid` in `passwd`, root refused. The walk is the caller's.
#[cfg(unix)]
fn resolve(passwd: &str, euid: u32) -> Result<PathBuf, PlaceRefusal> {
    if euid == 0 {
        return Err(PlaceRefusal::RunningAsRoot);
    }
    passwd_home(passwd, euid).ok_or(PlaceRefusal::Unreadable)
}

#[cfg(unix)]
mod imp {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::{Path, PathBuf};

    use super::OwnHome;
    use crate::PlaceRefusal;

    pub(super) fn own_home() -> Result<OwnHome, PlaceRefusal> {
        let euid = rustix::process::geteuid().as_raw();
        let passwd = fs::read_to_string("/etc/passwd").map_err(|_| PlaceRefusal::Unreadable)?;
        let home = super::resolve(&passwd, euid)?;
        walk_all(&home, Path::new("/"), euid)?;
        Ok(OwnHome { home })
    }

    /// Every level of `path` from `from` down must exist and be a plain folder.
    pub(super) fn walk_all(path: &Path, from: &Path, euid: u32) -> Result<(), PlaceRefusal> {
        walk(path, from, euid, false)
    }

    /// Every level of `path` below `from` that exists must be a plain folder; the first one that does not exist ends the walk.
    pub(super) fn walk_existing(path: &Path, from: &Path) -> Result<(), PlaceRefusal> {
        walk(path, from, rustix::process::geteuid().as_raw(), true)
    }

    fn walk(
        path: &Path,
        from: &Path,
        euid: u32,
        stop_at_missing: bool,
    ) -> Result<(), PlaceRefusal> {
        let mut level = PathBuf::new();
        for part in path.components() {
            level.push(part);
            if !level.starts_with(from) {
                continue;
            }
            let meta = match fs::symlink_metadata(&level) {
                Ok(meta) => meta,
                Err(e) if stop_at_missing && e.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(());
                }
                Err(_) => return Err(PlaceRefusal::Unreadable),
            };
            if meta.file_type().is_symlink() {
                return Err(PlaceRefusal::LinkOnTheWay);
            }
            if !meta.is_dir() {
                return Err(PlaceRefusal::Unreadable);
            }
            if meta.mode() & 0o022 != 0 {
                return Err(PlaceRefusal::WritableByOthers);
            }
            if meta.uid() != 0 && meta.uid() != euid {
                return Err(PlaceRefusal::NotOwnedByUs);
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn own_home_of(
        passwd: &str,
        euid: u32,
        from: &Path,
    ) -> Result<OwnHome, PlaceRefusal> {
        let home = super::resolve(passwd, euid)?;
        walk_all(&home, from, euid)?;
        Ok(OwnHome { home })
    }
}

#[cfg(not(unix))]
mod imp {
    use std::path::Path;

    use super::OwnHome;
    use crate::PlaceRefusal;

    pub(super) fn own_home() -> Result<OwnHome, PlaceRefusal> {
        Err(PlaceRefusal::Unreadable)
    }

    pub(super) fn walk_existing(_: &Path, _: &Path) -> Result<(), PlaceRefusal> {
        Err(PlaceRefusal::Unreadable)
    }
}

#[cfg(all(test, unix))]
mod tests;
