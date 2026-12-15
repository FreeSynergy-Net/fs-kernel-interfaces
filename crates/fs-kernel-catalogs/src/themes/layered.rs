//! A user source next to a system source.
//!
//! Pattern: Composite - two registries answer as one; the system's first, the user's never replaces it in silence.

use super::{Origin, StyleName, ThemeError, ThemeFile, ThemeKind, ThemeRef, ThemeRegistry};

/// Pattern: Composite - a user source next to a system source. A name that both have is listed twice (with its origin);
/// asked without an origin the system's answers, the user's is reached as `name@user`.
#[derive(Debug, Clone, Copy)]
pub struct Layered<S, U> {
    /// The system folder's source.
    pub system: S,
    /// The user folder's source.
    pub user: U,
}

/// The first answer that is not "not found": the system's, else the user's.
fn first_source<T>(
    system: Result<T, ThemeError>,
    user: impl FnOnce() -> Result<T, ThemeError>,
) -> Result<T, ThemeError> {
    match system {
        Err(ThemeError::NotFound(_)) => user(),
        other => other,
    }
}

impl<S: ThemeRegistry, U: ThemeRegistry> ThemeRegistry for Layered<S, U> {
    fn names(&self, kind: ThemeKind) -> Vec<StyleName> {
        let mut all = self.system.names(kind);
        all.extend(self.user.names(kind));
        all.sort();
        all.dedup();
        all
    }

    fn load(&self, kind: ThemeKind, name: &StyleName) -> Result<ThemeFile, ThemeError> {
        first_source(self.system.load(kind, name), || self.user.load(kind, name))
    }

    fn entries(&self, kind: ThemeKind) -> Vec<ThemeRef> {
        let mut all = self.system.entries(kind);
        all.extend(self.user.entries(kind));
        all.sort();
        all.dedup();
        all
    }

    fn load_from(&self, kind: ThemeKind, key: &ThemeRef) -> Result<ThemeFile, ThemeError> {
        match key.origin {
            None => self.load(kind, &key.name),
            Some(Origin::System) => self.system.load_from(kind, key),
            Some(Origin::User) => self.user.load_from(kind, key),
        }
    }

    fn index(&self, kind: ThemeKind, name: &StyleName) -> Result<ThemeFile, ThemeError> {
        first_source(self.system.index(kind, name), || {
            self.user.index(kind, name)
        })
    }
}
