//! Pattern: Value object – the software kind's own entry type behind [`Entry`](crate::Entry).

use std::any::Any;
use std::collections::BTreeMap;

use fs_kernel_formats::{FormatSpec, ServiceSpec};
use fs_kernel_signing::Digest;

use fs_kernel_os::PackageName;

use super::{Artifact, Declared, Release, Requirement, TargetId};
use fs_kernel_types::BasicValue;

use crate::{Entry, EntryId, Line, Prose};

/// One release of a package: what the publisher says about it and the files that exist for it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Released {
    /// The version as written.
    pub version: Release,
    /// The day it came out, as the file writes it (ISO 8601 date or date-time); `None` when the file has none.
    pub date: Option<String>,
    /// True for a release the publisher marks as not final (`AppStream`: `type="development"`). Shown as such.
    pub development: bool,
    /// What changed.
    pub notes: Prose,
    /// The files of this release, all targets. May be empty: a release that is announced but not built.
    pub artifacts: Vec<Artifact>,
}

impl Released {
    /// A release without date, notes or files; the reader fills the rest.
    #[must_use]
    pub fn new(version: Release) -> Self {
        Self {
            version,
            date: None,
            development: false,
            notes: Prose::default(),
            artifacts: Vec::new(),
        }
    }

    /// The file of this release for a target, if one exists.
    #[must_use]
    pub fn artifact(&self, target: &TargetId) -> Option<&Artifact> {
        self.artifacts.iter().find(|a| &a.cell.target == target)
    }
}

/// A picture of the package as the catalog names it. Whether it may be SHOWN (https, hash, clear licence) is a rule
/// of the catalog module, not of this value: the value carries what the file says, nothing is dropped here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Screenshot {
    /// Address of the picture.
    pub url: String,
    /// SHA-256 of the picture, when the file names one.
    pub digest: Option<Digest>,
    /// The line under it.
    pub caption: Line,
    /// Licence of the picture (SPDX expression), when the file names one.
    pub licence: Option<String>,
}

impl Screenshot {
    /// A picture by address; the reader fills the rest.
    #[must_use]
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_owned(),
            digest: None,
            caption: Line::default(),
            licence: None,
        }
    }
}

/// One package as the software catalog offers it. Replaces the per-format fields of today's reader (`rpms`, `debs`,
/// `exes`): the files are ONE list per release, each says its target, so a new format adds no field.
///
/// The offer carries what the file says, for every machine and every language. What ONE machine or person gets
/// is asked of it ([`Offer::for_target`], [`Translated::show`](crate::Translated::show)); whether the entry is locked, fits this machine or may be
/// installed is decided by the module `packages` from the properties – never by a reader of the file.
///
/// Texts are checked values (`fs-kernel-types`): a text of the file the door refuses is left out and reported in
/// [`Reading::skipped`](crate::Reading), with the entry kept when its name and one title remain.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Offer {
    /// The `AppStream` component id.
    pub name: PackageName,
    /// The name to show.
    pub title: Line,
    /// One line.
    pub summary: Line,
    /// The long text.
    pub description: Prose,
    /// The releases, NEWEST FIRST. The reader puts them in this order with the catalog's
    /// [`VersionOrder`](super::VersionOrder); nobody sorts them again. May be empty: an entry that is announced
    /// ("coming soon") is an offer without a release, shown as such and not skipped.
    pub releases: Vec<Released>,
    /// Pictures.
    pub screenshots: Vec<Screenshot>,
    /// What the package provides, by the element name of the standard (`mediatype`, `binary`, `dbus` ...).
    pub provides: BTreeMap<String, Vec<String>>,
    /// Everything else the standard carries (`homepage`, `fs:kind`, `fs:facets` ...), by its key.
    pub properties: BTreeMap<String, String>,
    /// The other packages this one needs (`<requires><id>`), as the reader found them. A reader carries each item
    /// whole or not at all: an item it cannot carry (no usable id, an unknown comparison, a version the door refuses,
    /// a requirement on the offer itself) is reported and the entry loses its files - never dropped silently, never
    /// carried half. `<recommends>` and `<supports>` are not in this list. The install flow reads only this field.
    pub requires: Vec<Requirement>,
    /// The formats the package handles, as the package itself declares them (the catalog copies, nobody types it
    /// twice). A reader carries a declaration whole or reports it ([`FormatSpec::faults`]); it never mends one.
    /// The format directory IS this field over all offers: [`open::answer`](crate::open::answer) reads nothing else.
    pub formats: Vec<FormatSpec>,
    /// The services without a standard the package serves (a connection package), declared the same way.
    pub services: Vec<ServiceSpec>,
    /// What the package declares about its kinds and what it uses of other modules (`fs:` values the catalog generator
    /// derives from the package's own description). Empty = not declared, never "none exist".
    pub declared: Declared,
}

impl Offer {
    /// An offer with a name and a title; the reader fills the rest.
    #[must_use]
    pub fn new(name: PackageName, title: Line) -> Self {
        Self {
            name,
            title,
            summary: Line::default(),
            description: Prose::default(),
            releases: Vec::new(),
            screenshots: Vec::new(),
            provides: BTreeMap::new(),
            properties: BTreeMap::new(),
            requires: Vec::new(),
            formats: Vec::new(),
            services: Vec::new(),
            declared: Declared::default(),
        }
    }

    /// The newest release, with or without files. Releases marked `development` count too: which channel a person
    /// follows is a profile, applied by the module `packages`, not here.
    #[must_use]
    pub fn newest(&self) -> Option<&Released> {
        self.releases.first()
    }

    /// The newest release that HAS a file for this target, and that file. An older release is still offered to a
    /// machine the newest one was not built for. `development` releases count too (see [`Offer::newest`]).
    #[must_use]
    pub fn for_target(&self, target: &TargetId) -> Option<(&Released, &Artifact)> {
        self.releases
            .iter()
            .find_map(|r| r.artifact(target).map(|a| (r, a)))
    }
}

impl Entry for Offer {
    fn id(&self) -> EntryId {
        EntryId(self.name.as_str().to_owned())
    }

    fn title(&self) -> String {
        self.title
            .untagged()
            .map(BasicValue::canonical)
            .unwrap_or_default()
    }

    fn summary(&self) -> String {
        self.summary
            .untagged()
            .map(BasicValue::canonical)
            .unwrap_or_default()
    }

    fn revision(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for release in &self.releases {
            let mut hashes: Vec<&str> = release
                .artifacts
                .iter()
                .map(|a| a.digest.as_str())
                .collect();
            hashes.sort_unstable();
            parts.push(format!("{} {}", release.version, hashes.join(" ")));
        }
        parts.join(" | ")
    }

    fn property(&self, key: &str) -> Option<String> {
        self.properties.get(key).cloned()
    }

    /// Many-valued for the format directory: [`FACT_READS`](crate::open::FACT_READS) and
    /// [`FACT_WRITES`](crate::open::FACT_WRITES) hold for EVERY media type one of [`Offer::formats`] reads or writes.
    fn holds(&self, key: &str, value: &str) -> bool {
        let names = |format: &&FormatSpec| format.media_type.as_str() == value;
        match key {
            crate::open::FACT_READS => self.formats.iter().filter(|f| f.reads).any(|f| names(&f)),
            crate::open::FACT_WRITES => self.formats.iter().filter(|f| f.writes).any(|f| names(&f)),
            _ => self.property(key).as_deref() == Some(value),
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
