//! What a rule of a kind says.
//!
//! Pattern: Result Object - the answer is the `Ruling` of the decision standard; this file holds what one thing lacking
//! for a no is, and the AND of the standard that puts the rulings of a kind together: the one that keeps every no.

use fs_kernel_decision::{ProblemKind, ReasonCode, Reasons, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

use crate::{AbilityKey, ActorKindKey, Warnings};

/// The ruling of a rule of a kind: yes with what follows from it, no with all that is lacking.
pub type KindRuling = Ruling<Warnings, Reasons<Missing>>;

/// Both rulings together, THE one place they are combined: the collecting AND of the standard
/// ([`Ruling::and_keeping`]), so two no keep all that is lacking.
pub(crate) fn collected(left: KindRuling, right: KindRuling) -> KindRuling {
    left.and_keeping(right, Warnings::joined)
}

/// Pattern: Strategy - the kind of problem of a no of a kind of actor (`actor-kind-refused`, 409).
pub struct KindRefused;

impl Keyed for KindRefused {
    fn key(&self) -> &'static str {
        "actor-kind-refused"
    }
}

impl ProblemKind for KindRefused {
    fn status(&self) -> Status {
        const CONFLICT: Status = Status::fixed(409);
        CONFLICT
    }
}

/// Pattern: Value Object - one thing that is lacking: its code (the program words it) and what it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    code: ReasonCode,
    kind: Option<ActorKindKey>,
    ability: Option<AbilityKey>,
}

impl Missing {
    /// A kind of the change is unknown (its package is not there).
    pub const KIND_UNKNOWN: ReasonCode = ReasonCode::fixed("kind-unknown");
    /// The two kinds do not live in the same home module, or one lives in none.
    pub const OTHER_HOME: ReasonCode = ReasonCode::fixed("other-home");
    /// The change would give or take an ability no change of kind ever alters.
    pub const FIXED_ABILITY: ReasonCode = ReasonCode::fixed("fixed-ability");
    /// The change would give or take an ability nobody knows, so it may be a fixed one.
    pub const ABILITY_UNKNOWN: ReasonCode = ReasonCode::fixed("ability-unknown");

    /// The thing `code` names.
    #[must_use]
    pub fn named(code: ReasonCode) -> Self {
        Self {
            code,
            kind: None,
            ability: None,
        }
    }

    /// It is about `kind`.
    #[must_use]
    pub fn about_kind(mut self, kind: ActorKindKey) -> Self {
        self.kind = Some(kind);
        self
    }

    /// It is about `ability`.
    #[must_use]
    pub fn about_ability(mut self, ability: AbilityKey) -> Self {
        self.ability = Some(ability);
        self
    }

    /// The code.
    #[must_use]
    pub fn code(&self) -> &ReasonCode {
        &self.code
    }

    /// The kind it is about, if it is about one.
    #[must_use]
    pub fn kind(&self) -> Option<&ActorKindKey> {
        self.kind.as_ref()
    }

    /// The ability it is about, if it is about one.
    #[must_use]
    pub fn ability(&self) -> Option<&AbilityKey> {
        self.ability.as_ref()
    }
}

/// One thing lacking is a reason of the standard; a no carries all of them as [`Reasons`], which answers with the code
/// of the first one.
impl Why for Missing {
    fn kind(&self) -> &'static dyn ProblemKind {
        &KindRefused
    }

    fn code(&self) -> ReasonCode {
        self.code.clone()
    }
}
