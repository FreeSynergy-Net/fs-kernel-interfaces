//! Themes found by name: the interface (readers and folders are adapters behind it).
//!
//! Pattern: Repository + Registry, generic over the kind of resource ([`ThemeKind`]) - [`ThemeRegistry`] lists names and
//! loads by name; a folder reader and the in-memory registry are adapters behind it. A theme is only text (no code), found
//! by its name in the system folder and the user's data folder. The user's theme never replaces the system's of the
//! same name in silence: both are listed with their origin ([`ThemeRef`]).

use super::{Origin, ThemeKind, ThemeName, ThemeRef};

/// One theme found: its name, where it came from, its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeFile {
    /// The name (of the set; for a part `soft.light`).
    pub name: ThemeName,
    /// The folder it came from.
    pub origin: Origin,
    /// The text, unparsed.
    pub text: String,
}

/// Why a theme could not be given.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    /// No source has this theme.
    NotFound(ThemeRef),
    /// The source exists but could not be read; the first error line.
    Unreadable(String),
}

/// Pattern: Repository + Registry - something that lists the names of one kind and loads one by name; folders, memory
/// and layers are the adapters.
pub trait ThemeRegistry {
    /// All names of this kind, sorted, each once. A style of two appearances is listed once (`soft`); its parts
    /// `soft.light` and `soft.dark` are loaded by those names but not listed.
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName>;

    /// The theme with this name. When several sources have it, the first source answers (the system's); the others are
    /// reached by [`load_from`](Self::load_from).
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when no source has the name; [`ThemeError::Unreadable`] when reading failed.
    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError>;

    /// Every theme of this kind with its origin: a name that two sources have is listed twice. Sorted by name, then
    /// origin. The default knows no origin and lists [`names`](Self::names).
    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        self.names(kind).into_iter().map(ThemeRef::any).collect()
    }

    /// The theme of this key: with an origin only a theme of that source, without one the same as
    /// [`load`](Self::load).
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when the source has no such theme; otherwise as [`load`](Self::load).
    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        let file = self.load(kind, &key.name)?;
        match key.origin {
            Some(o) if o != file.origin => Err(ThemeError::NotFound(key.clone())),
            _ => Ok(file),
        }
    }

    /// The index file of a set ([`ThemeKind::index_file`]) as text, from the folder of the set only. The default has none.
    ///
    /// # Errors
    /// [`ThemeError::NotFound`] when the set has no index file (the default for every adapter that knows none).
    fn index(&self, _kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        Err(ThemeError::NotFound(ThemeRef::any(name.clone())))
    }
}

/// A registry seen through a reference is the same registry.
impl<R: ThemeRegistry + ?Sized> ThemeRegistry for &R {
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName> {
        (**self).names(kind)
    }

    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        (**self).load(kind, name)
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        (**self).entries(kind)
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        (**self).load_from(kind, key)
    }

    fn index(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        (**self).index(kind, name)
    }
}

/// A layer that may be missing: `None` has no themes.
impl<R: ThemeRegistry> ThemeRegistry for Option<R> {
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName> {
        self.as_ref().map_or_else(Vec::new, |r| r.names(kind))
    }

    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(ThemeRef::any(name.clone()))),
            |r| r.load(kind, name),
        )
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        self.as_ref().map_or_else(Vec::new, |r| r.entries(kind))
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(key.clone())),
            |r| r.load_from(kind, key),
        )
    }

    fn index(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        self.as_ref().map_or_else(
            || Err(ThemeError::NotFound(ThemeRef::any(name.clone()))),
            |r| r.index(kind, name),
        )
    }
}
