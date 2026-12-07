//! ONE registry type for every category of variants.
//!
//! Pattern: Registry (`coding.md` section 2) - key -> object behind one trait; a new variant is one object plus one `register` call, no
//! existing file changes. Deviation: filled explicitly by the composition root (no `inventory`/`linkme`: link-time collection does
//! not work for a module that is loaded later or runs in another process); a later-loaded variant registers a proxy object the same way.

use std::collections::BTreeMap;
use std::fmt;

/// Pattern: Registry (entry side) - every variant names itself; the key is its only identity in the registry.
/// Spelling: lower case, digits and `.`, `-`, `_` (`person.update`, `all`, `linux-gnu`); a version as `name@x.y.z` where one is needed.
pub trait Keyed {
    /// The key of this variant. The same on every call.
    fn key(&self) -> &str;
}

/// Why a variant was not registered. Nothing changed in the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// The key is taken: a second variant under the same key is refused, never replaced silently (no shadowing).
    Taken(String),
    /// The variant has an empty key.
    EmptyKey,
}

impl Refused {
    /// The code for stderr and messages.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Taken(_) => "registry-key-taken",
            Self::EmptyKey => "registry-key-empty",
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taken(key) => write!(f, "{}: {key}", self.code()),
            Self::EmptyKey => f.write_str(self.code()),
        }
    }
}

impl std::error::Error for Refused {}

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
    /// [`Refused`]: the key is empty or in use; nothing changed.
    pub fn register(&mut self, entry: Box<T>) -> Result<&mut Self, Refused> {
        self.insert(entry)?;
        Ok(self)
    }

    /// [`Registry::register`], answering the key the variant is stored under. The key is read ONCE: a caller that keeps its
    /// own index beside the registry uses this answer and never asks the variant again.
    ///
    /// # Errors
    /// [`Refused`]: the key is empty or in use; nothing changed.
    pub fn insert(&mut self, entry: Box<T>) -> Result<String, Refused> {
        let key = entry.key().to_owned();
        if key.is_empty() {
            return Err(Refused::EmptyKey);
        }
        if self.entries.contains_key(&key) {
            return Err(Refused::Taken(key));
        }
        self.entries.insert(key.clone(), entry);
        Ok(key)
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
