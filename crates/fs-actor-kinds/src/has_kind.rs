//! What a view of an actor says about its kind.
//!
//! Pattern: Adapter - views and references that were built before actor kinds answer with a kind key. The coarse word of a
//! reference (`PersonArt`) becomes a key HERE and nowhere else.

use fs_kernel_types::{PersonArt, PersonRef};

use crate::ActorKindKey;

/// Pattern: Adapter - an actor, or a view of one, that names its kind.
///
/// The key is the COARSEST kind that is certainly true of what is at hand, never a guess upwards: a person without a mark
/// is `core.person`, not `core.human`; an organisation is `core.group`, not `core.legal-person`. So an ability the key does
/// not grant is "not shown here", not "proven absent"; whoever needs the fine kind asks the home module. A kind grants no
/// right, and no door decides by this.
pub trait HasActorKind {
    /// The kind of this actor, as far as it is known here.
    fn actor_kind(&self) -> ActorKindKey;
}

impl HasActorKind for PersonRef {
    /// From the cached word of the reference; a word this code does not know is only an actor.
    fn actor_kind(&self) -> ActorKindKey {
        match self.art {
            PersonArt::Person => ActorKindKey::person(),
            PersonArt::Profile => ActorKindKey::profile(),
            PersonArt::Group | PersonArt::Organization => ActorKindKey::group(),
            _ => ActorKindKey::top(),
        }
    }
}
