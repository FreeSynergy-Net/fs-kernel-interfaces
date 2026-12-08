//! What a rule of a kind says.
//!
//! Pattern: Result Object - the answer is the `Ruling` of the decision standard; this file holds what its yes and its
//! no carry, and the one merge the standard does not have: an AND that keeps every no.

use fs_kernel_decision::{ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

use crate::{AbilityKey, ActorKindKey, Warnings};

/// The ruling of a rule of a kind: yes with what follows from it, no with all that is lacking.
pub type KindRuling = Ruling<Warnings, Lacking>;

/// Both rulings together, THE one place they are combined. Two no keep all that is lacking: `Ruling::and` keeps only
/// the left reason, so this one pair is joined here; every other pair is the AND of the standard.
// To be removed, with `Lacking`, once fs-kernel-decision offers a collecting AND (card at C4).
pub(crate) fn collected(left: KindRuling, right: KindRuling) -> KindRuling {
    match (left, right) {
        (Ruling::No(a), Ruling::No(b)) => Ruling::No(a.joined(b)),
        (left, right) => left.and(right, Warnings::joined),
    }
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

/// Pattern: Value Object - what is lacking for a no; never empty, a no always says why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacking {
    first: Missing,
    more: Vec<Missing>,
}

impl Lacking {
    /// `missing` is lacking.
    #[must_use]
    pub fn of(missing: Missing) -> Self {
        Self {
            first: missing,
            more: Vec::new(),
        }
    }

    /// And `missing` as well.
    #[must_use]
    pub fn and(mut self, missing: Missing) -> Self {
        self.more.push(missing);
        self
    }

    /// What is lacking here, then what is lacking in `other`.
    #[must_use]
    pub fn joined(mut self, other: Self) -> Self {
        self.more.push(other.first);
        self.more.extend(other.more);
        self
    }

    /// All that is lacking, in the order it was added.
    pub fn iter(&self) -> impl Iterator<Item = &Missing> {
        std::iter::once(&self.first).chain(&self.more)
    }
}

/// As a reason of the standard it answers with the code of the first thing lacking; [`Lacking::iter`] has them all.
impl Why for Lacking {
    fn kind(&self) -> &'static dyn ProblemKind {
        &KindRefused
    }

    fn code(&self) -> ReasonCode {
        self.first.code.clone()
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
