//! The name of a theme: one rule for a name, in the name object.
//!
//! Pattern: Value Object - parse, don't validate: a `ThemeName` is a name that stays in its folder and in a list.

use std::fmt;

use fs_kernel_types::TypeProblem;

/// Is `name` a name that stays in its folder and in a list: not empty, no `,`, no `@` (it names the source:
/// `soft@user`), no blank, no path, not hidden? THE one rule; [`ThemeName::parse`] asks it.
#[must_use]
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ',', '@'])
        && !name.contains(char::is_whitespace)
}

/// Pattern: Value Object - the name of a style, icon set, font, motion or sound (`soft`, `soft.light`): never a path, a
/// list or an origin. What a registry lists and loads by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ThemeName(String);

impl ThemeName {
    /// The name `text`.
    ///
    /// # Errors
    /// `Empty` for no text; `Character` for a name that breaks [`is_valid_name`].
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if !is_valid_name(text) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The name as written, for the outer edge (a file name, a setting).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Is this a part of a theme of two appearances (`soft.light`, `soft.dark`)? Parts are loaded by their name but not
    /// listed.
    #[must_use]
    pub fn is_part(&self) -> bool {
        self.0
            .rsplit_once('.')
            .is_some_and(|(_, end)| end == "light" || end == "dark")
    }
}

impl fmt::Display for ThemeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
