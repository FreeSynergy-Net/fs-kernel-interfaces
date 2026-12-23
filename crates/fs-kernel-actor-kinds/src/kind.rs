//! A kind of actor.
//!
//! Pattern: Registry entry + Template Method.

use std::sync::Arc;

use fs_kernel_registry::Keyed;

use crate::{AbilitySays, ActorKindKey, As2Actor, HomeKey, KindRule, TextKey, TrackKey};

/// Pattern: Registry entry + Template Method - a kind declares only its difference; [`crate::ResolvedKind`] merges the
/// parents. `Keyed::key` is the text of [`ActorKind::kind_key`].
pub trait ActorKind: Keyed + Send + Sync {
    /// The key of this kind.
    fn kind_key(&self) -> &ActorKindKey;

    /// The kinds this one is a kind of, in the order of declaration; empty only for [`ActorKindKey::top`].
    fn extends(&self) -> &[ActorKindKey];

    /// The text a person reads.
    fn label(&self) -> TextKey;

    /// The home module; `None` = as the parents say.
    fn home(&self) -> Option<HomeKey> {
        None
    }

    /// The `ActivityStreams` 2.0 type; `None` = as the parents say.
    fn as2_type(&self) -> Option<As2Actor> {
        None
    }

    /// The abilities this kind itself speaks about, never those of a parent.
    fn abilities(&self) -> &[AbilitySays] {
        &[]
    }

    /// The state tracks this kind adds; an actor holds at most one state per track.
    fn tracks(&self) -> &[TrackKey] {
        &[]
    }

    /// The rules this kind adds; the rules of the parents stay.
    fn rules(&self) -> Vec<Arc<dyn KindRule>> {
        Vec::new()
    }
}
