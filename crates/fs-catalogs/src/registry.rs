//! Pattern: Registry – key -> object behind one trait; a new variant is one object plus one `register`, no existing code changes.
//!
//! STAND-IN (06.12.2026): the same API as `fs_interfaces::object::{Keyed, Registry, Taken}` of the data-model session
//! (branch `unreviewed/object-model`, 0ce065b), so the swap is ONE `pub use` here and no caller changes. Kept apart only
//! because the crate `fs-interfaces` pulls capnp and fs-types into the build tool; asked of the data model: a leaf crate
//! for these three names. Nothing else may grow in this file.

use std::collections::BTreeMap;
use std::fmt;

/// Pattern: Registry (entry side) - every variant names itself; the key is its only identity in the registry.
/// Here: lower case, digits, `-` and `_` (`software`, `linux-gnu`, `deb`, `github-release`).
pub trait Keyed {
    /// The key of this variant. The same on every call.
    fn key(&self) -> &str;
}

/// The key is taken: a second variant under the same key is refused, never replaced silently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken(pub String);

impl fmt::Display for Taken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "registry-key-taken: {}", self.0)
    }
}

impl std::error::Error for Taken {}

/// Pattern: Registry - key -> variant object, in key order. `T` is the trait of the category (`dyn Handler<S>`, `dyn Renderer` ...).
pub struct Registry<T: ?Sized> {
    entries: BTreeMap<String, Box<T>>,
}

impl<T: ?Sized + Keyed> Registry<T> {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Add a variant under its own key.
    ///
    /// # Errors
    /// [`Taken`]: the key is in use; nothing changed.
    pub fn register(&mut self, entry: Box<T>) -> Result<&mut Self, Taken> {
        let key = entry.key().to_owned();
        if self.entries.contains_key(&key) {
            return Err(Taken(key));
        }
        self.entries.insert(key, entry);
        Ok(self)
    }

    /// The variant under `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(key).map(|b| &**b)
    }

    /// All variants in key order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.entries.values().map(|b| &**b)
    }

    /// All keys in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// How many variants.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<T: ?Sized + Keyed> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: ?Sized> fmt::Debug for Registry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.entries.keys()).finish()
    }
}
