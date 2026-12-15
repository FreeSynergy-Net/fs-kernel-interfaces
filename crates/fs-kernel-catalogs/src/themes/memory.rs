//! A registry held in memory.
//!
//! Pattern: Adapter (the reference implementation of [`ThemeRegistry`]) - the fake of the tests and a source for built-in
//! text; the kit runs against it.

use std::collections::BTreeMap;

use super::{Origin, ThemeError, ThemeFile, ThemeKind, ThemeName, ThemeRef, ThemeRegistry};

/// Pattern: Adapter - a registry held in memory.
#[derive(Debug, Clone, Default)]
pub struct MemoryRegistry {
    origin: Option<Origin>,
    items: BTreeMap<(ThemeKind, ThemeName), String>,
    indexes: BTreeMap<(ThemeKind, ThemeName), String>,
}

impl MemoryRegistry {
    /// An empty registry whose themes report this origin.
    #[must_use]
    pub fn new(origin: Origin) -> Self {
        Self {
            origin: Some(origin),
            ..Self::default()
        }
    }

    /// Add a theme.
    #[must_use]
    pub fn with(mut self, kind: ThemeKind, name: &ThemeName, text: &str) -> Self {
        self.items.insert((kind, name.clone()), text.to_owned());
        self
    }

    /// Add the index file of a set (`theme.toml`, `index.theme`).
    #[must_use]
    pub fn with_index(mut self, kind: ThemeKind, name: &ThemeName, text: &str) -> Self {
        self.indexes.insert((kind, name.clone()), text.to_owned());
        self
    }

    fn origin(&self) -> Origin {
        self.origin.unwrap_or(Origin::System)
    }

    fn file(&self, name: &ThemeName, text: &str) -> ThemeFile {
        ThemeFile {
            name: name.clone(),
            origin: self.origin(),
            text: text.to_owned(),
        }
    }
}

impl ThemeRegistry for MemoryRegistry {
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName> {
        self.items
            .keys()
            .filter(|(k, n)| *k == kind && !n.is_part())
            .map(|(_, n)| n.clone())
            .collect()
    }

    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        self.items
            .get(&(kind, name.clone()))
            .map(|text| self.file(name, text))
            .ok_or_else(|| ThemeError::NotFound(ThemeRef::any(name.clone())))
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        let origin = self.origin();
        self.names(kind)
            .into_iter()
            .map(|n| ThemeRef::of(n, origin))
            .collect()
    }

    fn index(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        self.indexes
            .get(&(kind, name.clone()))
            .map(|text| self.file(name, text))
            .ok_or_else(|| ThemeError::NotFound(ThemeRef::any(name.clone())))
    }
}
