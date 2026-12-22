//! A theme is named by its name and the source it comes from: `soft`, `soft@system`, `soft@user`.
//!
//! Pattern: Value Object (name + optional origin), the key of a theme: two sources may hold the same name and both stay
//! visible.

use std::fmt;

use fs_kernel_types::TypeProblem;

use super::ThemeName;

/// Which folder a theme came from.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Origin {
    /// The system folder.
    System,
    /// The user's data folder.
    User,
}

impl Origin {
    /// The word of this origin after the `@` of a [`ThemeRef`].
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
        }
    }

    /// The old name of [`word`](Self::word), kept as an adapter until the next breaking release.
    #[deprecated(since = "0.7.2", note = "renamed to `word`")]
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.word()
    }
}

/// The key of a theme: its name and, when known, where it comes from.
///
/// Without an origin the sources are asked in their order (the system's first); the user's theme of the same name is
/// never taken in silence, it is named with `@user`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ThemeRef {
    /// The name.
    pub name: ThemeName,
    /// The source, `None` when the list does not say.
    pub origin: Option<Origin>,
}

impl ThemeRef {
    /// A theme of this name from any source.
    #[must_use]
    pub fn any(name: ThemeName) -> Self {
        Self { name, origin: None }
    }

    /// A theme of this name from this source.
    #[must_use]
    pub fn of(name: ThemeName, origin: Origin) -> Self {
        Self {
            name,
            origin: Some(origin),
        }
    }

    /// Reads `name`, `name@system` or `name@user`.
    ///
    /// # Errors
    /// The name is not a [`ThemeName`] (this includes any other `@`).
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        for origin in [Origin::System, Origin::User] {
            if let Some(name) = text
                .strip_suffix(origin.word())
                .and_then(|t| t.strip_suffix('@'))
            {
                return Ok(Self::of(ThemeName::parse(name)?, origin));
            }
        }
        Ok(Self::any(ThemeName::parse(text)?))
    }

    /// The same source with another name (a part of the theme: `soft.light`).
    #[must_use]
    pub fn with_name(&self, name: ThemeName) -> Self {
        Self {
            name,
            origin: self.origin,
        }
    }
}

impl fmt::Display for ThemeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.origin {
            Some(o) => write!(f, "{}@{}", self.name, o.word()),
            None => write!(f, "{}", self.name),
        }
    }
}
