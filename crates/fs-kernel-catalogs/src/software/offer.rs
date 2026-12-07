//! Pattern: Value object – the software kind's own entry type behind [`Entry`](crate::Entry).

use std::any::Any;
use std::collections::BTreeMap;

use super::{Artifact, PackageName, Release};
use crate::{Entry, EntryId};

/// One package as the software catalog offers it. Replaces the per-format fields of today's reader (`rpms`, `debs`,
/// `exes`): the artifacts are ONE list, each says its target, so a new format adds no field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The `AppStream` component id.
    pub name: PackageName,
    /// The name to show.
    pub title: String,
    /// One line.
    pub summary: String,
    /// Newest release that has an artifact.
    pub version: Release,
    /// The artifacts of that release, all targets.
    pub artifacts: Vec<Artifact>,
    /// Everything else the standard carries (`homepage`, `fs:kind`, `fs:facets` ...), by its key.
    pub properties: BTreeMap<String, String>,
}

impl Entry for Offer {
    fn id(&self) -> EntryId {
        EntryId(self.name.as_str().to_owned())
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    fn summary(&self) -> String {
        self.summary.clone()
    }

    fn revision(&self) -> String {
        let mut hashes: Vec<&str> = self.artifacts.iter().map(|a| a.digest.as_str()).collect();
        hashes.sort_unstable();
        format!("{} {}", self.version, hashes.join(" "))
    }

    fn property(&self, key: &str) -> Option<String> {
        self.properties.get(key).cloned()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
