//! An absolute place.
//!
//! Pattern: Value Object (parse, don't validate) - a directory the family names; a relative path is refused at the edge,
//! once.

use std::path::{Component, Path, PathBuf};

use crate::PlaceRefusal;

/// Pattern: Value Object - an absolute directory.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Anchor(PathBuf);

impl Anchor {
    /// The place `path`.
    ///
    /// # Errors
    /// [`PlaceRefusal::NotAbsolute`]: a relative path is no place.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, PlaceRefusal> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(PlaceRefusal::NotAbsolute)
        }
    }

    /// The path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Whether `other` is this place or lies below it (by path parts, never by text). A `..` in `other` is never below
    /// anything: it could climb out.
    #[must_use]
    pub fn holds(&self, other: &Path) -> bool {
        let climbs = other
            .components()
            .any(|part| matches!(part, Component::ParentDir));
        !climbs && other.starts_with(&self.0)
    }
}

/// Pattern: Value Object - the system anchors: where the starter, the modules, the programs and the shared files live.
/// These are security FLOORS (a program is trusted only below `starter`, `modules` or `programs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemAnchors {
    /// Where the starter lives.
    pub starter: Anchor,
    /// Where the modules live.
    pub modules: Anchor,
    /// Where the programs live.
    pub programs: Anchor,
    /// Shared files (texts, icons); data, never run.
    pub share: Anchor,
    /// Where the SYSTEM's own tools live (on Linux `/usr/bin`, `/usr/sbin`, `/bin`, `/sbin`): the floor of `Places::system_tool`, which
    /// only a package system's own tool (`apt-get`, `dnf`, `rpm`) may be proved under. Never run as a person's program.
    pub tools: Vec<Anchor>,
    /// THE CONTROL of elevation: the CLOSED list of exact absolute paths of the tools this family may run elevated (`/usr/bin/dnf`,
    /// `/usr/bin/rpm`, ...), as data of the family. `trust_system_tool` refuses every path that is not on it, however harmless its name;
    /// a name floor in the kernel (shells, interpreters, launchers) refuses `sh`, `env`, `python*` ... even when somebody lists them.
    ///
    /// The entries are REAL file paths: what is compared is the canonical path of the checked file (no link at any level, so the path
    /// asked is the path of the file); a path through a link, or a name that only resolves to a listed file, is not on the list.
    pub elevatable: Vec<std::path::PathBuf>,
}

impl SystemAnchors {
    /// The places a program may run from.
    #[must_use]
    pub fn runnable(&self) -> [&Anchor; 3] {
        [&self.starter, &self.modules, &self.programs]
    }

    /// Every anchor.
    #[must_use]
    pub fn all(&self) -> [&Anchor; 4] {
        [&self.starter, &self.modules, &self.programs, &self.share]
    }
}

/// Pattern: Value Object - the anchors of ONE person, from the OS's own API (XDG base directories, Known Folders), never
/// from an environment variable the caller can set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonAnchors {
    /// Where the person's data lives.
    pub data: Anchor,
    /// Where the runtime files live.
    pub runtime: Anchor,
    /// Where the person's configuration lives.
    pub config: Anchor,
    /// Where the person's STATE lives (logs, marks: not data, not config; XDG state). Fixed from the home by uid, never from the
    /// environment.
    pub state: Anchor,
}

impl PersonAnchors {
    /// Every anchor.
    #[must_use]
    pub fn all(&self) -> [&Anchor; 4] {
        [&self.data, &self.runtime, &self.config, &self.state]
    }

    /// Whether any anchor of this person lies in, over or on an anchor of `other`.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.all().iter().any(|mine| {
            other
                .all()
                .iter()
                .any(|theirs| mine.holds(theirs.path()) || theirs.holds(mine.path()))
        })
    }
}
