//! The resolved graph behind one door.
//!
//! Pattern: Facade.

use crate::{Ability, AbilityKey, ActorKindKey, KindGraph, ResolvedKind};

/// Pattern: Facade over the resolved graph. A directory says only what it knows; what is ruled from that stands in
/// [`KindRulings`](crate::KindRulings), which no directory can override.
pub trait KindDirectory: Send + Sync {
    /// The kind `kind`; `None` when it is unknown.
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind>;

    /// The ability `ability`; `None` when it is unknown.
    fn ability(&self, ability: &AbilityKey) -> Option<&dyn Ability>;

    /// All kinds and who extends whom.
    fn graph(&self) -> KindGraph;
}
