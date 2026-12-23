//! What a kind of actor can be.
//!
//! Pattern: Registry entry - an ability is a registered object; a new one is a new object.

use fs_kernel_registry::Keyed;

use crate::{AbilityKey, TextKey};

/// Pattern: Registry entry - one ability; it says itself whether a change of kind may give or take it.
/// `Keyed::key` is the text of [`Ability::ability_key`].
///
/// Every ability states its [`Binding`]; there is no default, so one that is forgotten does not build:
///
/// ```compile_fail,E0046
/// use fs_kernel_actor_kinds::{Ability, AbilityKey, TextKey};
/// use fs_kernel_registry::Keyed;
///
/// struct IsAi(AbilityKey);
///
/// impl Keyed for IsAi {
///     fn key(&self) -> &str { "is-ai" }
/// }
///
/// impl Ability for IsAi {
///     fn ability_key(&self) -> &AbilityKey { &self.0 }
///     fn label(&self) -> TextKey { unimplemented!() }
/// }
/// ```
pub trait Ability: Keyed + Send + Sync {
    /// The key of this ability.
    fn ability_key(&self) -> &AbilityKey;

    /// The text a person reads.
    fn label(&self) -> TextKey;

    /// Whether a change of kind may alter it.
    fn binding(&self) -> Binding;
}

/// Pattern: Value Object - whether a change of kind may give or take an ability. Closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Binding {
    /// A change of kind may give or take it. Said by the ability itself, never assumed.
    Changeable,
    /// No change of kind ever alters it (what an actor is: human, AI, machine).
    Fixed,
}

/// Pattern: Value Object - what a kind says about an ability. Closed: saying nothing is not naming it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Says {
    /// Actors of this kind have it.
    Grant,
    /// Actors of this kind never have it; no child gives it back.
    Never,
}

/// Pattern: Value Object - one own line of a kind: this ability, granted or never.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AbilitySays {
    ability: AbilityKey,
    says: Says,
}

impl AbilitySays {
    /// The kind grants `ability`.
    #[must_use]
    pub fn grant(ability: AbilityKey) -> Self {
        Self {
            ability,
            says: Says::Grant,
        }
    }

    /// The kind never has `ability`.
    #[must_use]
    pub fn never(ability: AbilityKey) -> Self {
        Self {
            ability,
            says: Says::Never,
        }
    }

    /// The ability.
    #[must_use]
    pub fn ability(&self) -> &AbilityKey {
        &self.ability
    }

    /// What is said about it.
    #[must_use]
    pub fn says(&self) -> Says {
        self.says
    }
}
