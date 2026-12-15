//! What a name stands for: one registry interface for every kind of resource.
//!
//! Pattern: Strategy (`Resolution`: `Merge` | `FirstHit`, fixed per kind) over a closed list of kinds ([`ThemeKind`]); no
//! copy per kind. Deviation: the kinds only name their folder, index file, bottom set and resolution.

use crate::registry::Keyed;

/// How the sets of a list are combined: one rule per kind.
///
/// The list of a setting is read bottom first, the one named last wins. `Merge` reads the list as it stands (the cascade
/// of CSS); `FirstHit` searches it from the top (icons, sounds: the first set that has the name).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// All sets are folded into one (styles, motion).
    Merge,
    /// The first set that has the name answers (icon sets, sounds, fonts).
    FirstHit,
}

/// What a name stands for: one registry interface for every kind of resource (no copy per kind).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ThemeKind {
    /// A style: tokens and effects as CSS variables.
    Style,
    /// An icon set, chosen by its name like a style.
    IconSet,
    /// A font (not a part of a style).
    Font,
    /// Animations (motion).
    Motion,
    /// Sounds.
    Sound,
}

impl ThemeKind {
    /// All kinds.
    pub const ALL: [ThemeKind; 5] = [
        Self::Style,
        Self::IconSet,
        Self::Font,
        Self::Motion,
        Self::Sound,
    ];

    /// The folder of this kind below a theme folder; the one place of this mapping.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Style => "styles",
            Self::IconSet => "icons",
            Self::Font => "fonts",
            Self::Motion => "motion",
            Self::Sound => "sound",
        }
    }

    /// How the sets of a list are combined.
    #[must_use]
    pub const fn resolution(self) -> Resolution {
        match self {
            Self::Style | Self::Motion => Resolution::Merge,
            Self::IconSet | Self::Sound | Self::Font => Resolution::FirstHit,
        }
    }

    /// The file in a set's folder that describes the set: `theme.toml` for the kinds read as CSS, `index.theme`
    /// (freedesktop) for icon sets, sounds and fonts.
    #[must_use]
    pub const fn index_file(self) -> &'static str {
        match self {
            Self::Style | Self::Motion => "theme.toml",
            Self::IconSet | Self::Sound | Self::Font => "index.theme",
        }
    }

    /// The set that lies below every list of this kind when nothing else does; `None` where there is none.
    #[must_use]
    pub const fn bottom(self) -> Option<&'static str> {
        match self {
            Self::Style => Some("admin"),
            Self::IconSet => Some("hicolor"),
            Self::Sound => Some("freedesktop"),
            Self::Motion | Self::Font => None,
        }
    }

    /// The word of this kind in a setting (`resource:<key>`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Style => "theme",
            Self::IconSet => "icon-set",
            Self::Font => "font",
            Self::Motion => "motion",
            Self::Sound => "sound",
        }
    }

    /// The kind of a [`word`](Self::word); `None` for a word no kind has.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.word() == word)
    }

    /// The old name of [`word`](Self::word), kept as an adapter until the next breaking release.
    #[deprecated(since = "0.7.2", note = "renamed to `word`")]
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.word()
    }

    /// The old name of [`from_word`](Self::from_word), kept as an adapter until the next breaking release.
    #[deprecated(since = "0.7.2", note = "renamed to `from_word`")]
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::from_word(key)
    }
}

impl Keyed for ThemeKind {
    fn key(&self) -> &'static str {
        self.word()
    }
}
