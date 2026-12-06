//! Pattern: Registry – things of one kind by id; a new thing is one `add`, no existing code changes.
//!
//! STAND-IN (06.12.2026): the data-model session owns the shared registry and the parent trait in `fs-interfaces`.
//! When they land, [`Named`] becomes the parent trait's identity and this type is replaced by theirs; the callers
//! keep `add` / `get` / `iter`. Nothing else may grow in this file.

/// A thing that has a fixed id inside its kind.
pub trait Named {
    /// The id (`software`, `linux-gnu`, `deb`, `github-release` ...): lower case, digits, `-` and `_`.
    fn id(&self) -> &str;
}

/// An id is taken already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duplicate(pub String);

/// The things of one kind, in the order they were added.
pub struct Registry<T: ?Sized + Named> {
    items: Vec<Box<T>>,
}

impl<T: ?Sized + Named> Registry<T> {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Adds one thing.
    ///
    /// # Errors
    /// [`Duplicate`] when the id is taken; the first one stays.
    pub fn add(&mut self, item: Box<T>) -> Result<(), Duplicate> {
        if self.get(item.id()).is_some() {
            return Err(Duplicate(item.id().to_owned()));
        }
        self.items.push(item);
        Ok(())
    }

    /// One thing by id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&T> {
        self.items.iter().map(Box::as_ref).find(|i| i.id() == id)
    }

    /// All things, in the order they were added.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter().map(Box::as_ref)
    }
}

impl<T: ?Sized + Named> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}
