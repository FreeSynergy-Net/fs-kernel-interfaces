//! The resolved graph behind one door.
//!
//! Pattern: Facade.

use crate::{AbilityKey, ActorFilter, ActorKindKey, Held, KindGraph, ResolvedKind};

/// Pattern: Facade over the resolved graph. A directory says what it knows ([`KindDirectory::resolve`] and
/// [`KindDirectory::graph`]); the questions about a kind are answered by the kind, alike in every directory.
pub trait KindDirectory: Send + Sync {
    /// The kind `kind`; `None` when it is unknown.
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind>;

    /// All kinds and who extends whom.
    fn graph(&self) -> KindGraph;

    /// Whether actors of `kind` have `ability`.
    fn has(&self, kind: &ActorKindKey, ability: &AbilityKey) -> Held {
        self.resolve(kind)
            .map_or(Held::Unknown, |known| known.has(ability))
    }

    /// Whether `kind` fits `filter`. An unknown kind fits none, not even the empty one: it is `Unknown`.
    fn matches(&self, kind: &ActorKindKey, filter: &ActorFilter) -> Held {
        self.resolve(kind)
            .map_or(Held::Unknown, |known| filter.fits(known))
    }
}
