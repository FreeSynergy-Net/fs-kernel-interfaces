//! The actor kind of a person view.
//!
//! Pattern: Adapter - the view of the directory answers `HasActorKind`. It stands beside the contract folder
//! `person_directory_v1/`, which stays as it is.

use fs_kernel_actor_kinds::{ActorKindKey, HasActorKind};

use crate::PersonView;

/// The mark first (an AI is never only "a person"), else the coarse kind of the reference.
impl HasActorKind for PersonView {
    fn actor_kind(&self) -> ActorKindKey {
        if self.ai {
            ActorKindKey::ai()
        } else {
            self.person.actor_kind()
        }
    }
}
