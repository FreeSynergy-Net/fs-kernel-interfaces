//! The kind of a seat.
//!
//! Pattern: Value Object - a kind word that the kinds data knows, checked once when the door builds the seat.

use fs_kernel_actor_kinds::{ActorKindKey, KindDirectory};
use fs_kernel_decision::Answer;

use super::GuardProblem;

/// Pattern: Value Object - the kind of a seat, as the actor kinds data declares it (`core.ai`, a bot, a service). It is made ONLY by
/// [`SeatKind::resolve`] against the directory of kinds, so a word the data does not know is refused at construction and this crate
/// holds no list of kind words. Whether a kind is an AI is decided ONCE at that point, from the kind itself or from the kinds it
/// extends: [`ActorKindKey::ai`] is the one word the floor needs. Stored guards never carry it: an allow-list names seats by name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SeatKind {
    key: ActorKindKey,
    ai: bool,
}

impl SeatKind {
    /// The kind `key` as `directory` knows it.
    ///
    /// # Errors
    /// [`GuardProblem::UnknownSeatKind`]: the directory does not know the kind.
    pub fn resolve(
        directory: &dyn KindDirectory,
        key: &ActorKindKey,
    ) -> Result<Self, GuardProblem> {
        let kind = directory
            .resolve(key)
            .ok_or(GuardProblem::UnknownSeatKind)?;
        let ai = ActorKindKey::ai();
        Ok(Self {
            key: key.clone(),
            ai: *kind.key() == ai || kind.ancestors().contains(&ai),
        })
    }

    /// The key of the kind.
    #[must_use]
    pub fn key(&self) -> &ActorKindKey {
        &self.key
    }

    /// Whether this is the kind `ai`, or a kind that extends it.
    #[must_use]
    pub fn is_ai(&self) -> bool {
        self.ai
    }

    /// What the compiled floor says about a seat of this kind: `No` for an AI that is not released, `Yes` for every other seat.
    #[must_use]
    pub fn floor_says(&self, released: bool) -> Answer {
        if self.ai && !released {
            Answer::No
        } else {
            Answer::Yes
        }
    }
}

#[cfg(test)]
impl SeatKind {
    /// A kind without a directory, for the unit tests of this crate only.
    pub(crate) fn assumed(ai: bool) -> Self {
        Self {
            key: if ai {
                ActorKindKey::ai()
            } else {
                ActorKindKey::top()
            },
            ai,
        }
    }
}
