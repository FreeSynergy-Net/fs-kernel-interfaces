//! The outcome of a decision.
//!
//! Pattern: Result Object - the answer is an object that carries what it is about.

use crate::{Answer, Pending, Why};

/// Pattern: Result Object - the four answers of a decision.
///
/// A closed set (a fifth would be another logic), so a `match` over it stays complete and the logic over it stands in
/// this type.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ruling<Y, N> {
    /// Decided for, with the result.
    Yes(Y),
    /// Decided against, with the reason.
    No(N),
    /// Null Object: this rule has no say about these objects.
    Nothing,
    /// Not decided yet: what is missing and/or when it will answer.
    NotYet(Pending),
}

impl<Y, N> Ruling<Y, N> {
    /// THE one way to a result: `Some` only for yes. Fail-closed: nothing, not-yet and no give `None`.
    #[must_use]
    pub fn granted(self) -> Option<Y> {
        match self {
            Self::Yes(result) => Some(result),
            Self::No(_) | Self::Nothing | Self::NotYet(_) => None,
        }
    }

    /// The Kleene projection for the world of conditions: yes and no stay, nothing and not-yet are `Open`.
    #[must_use]
    pub fn answer(&self) -> Answer {
        match self {
            Self::Yes(_) => Answer::Yes,
            Self::No(_) => Answer::No,
            Self::Nothing | Self::NotYet(_) => Answer::Open,
        }
    }

    /// The same ruling with the result turned by `f`.
    pub fn map_yes<Z>(self, f: impl FnOnce(Y) -> Z) -> Ruling<Z, N> {
        match self {
            Self::Yes(result) => Ruling::Yes(f(result)),
            Self::No(reason) => Ruling::No(reason),
            Self::Nothing => Ruling::Nothing,
            Self::NotYet(pending) => Ruling::NotYet(pending),
        }
    }

    /// The same ruling with the reason turned by `f`.
    pub fn map_no<M: Why>(self, f: impl FnOnce(N) -> M) -> Ruling<Y, M> {
        match self {
            Self::Yes(result) => Ruling::Yes(result),
            Self::No(reason) => Ruling::No(f(reason)),
            Self::Nothing => Ruling::Nothing,
            Self::NotYet(pending) => Ruling::NotYet(pending),
        }
    }
}

/// A two-valued rule is a kind of decision too.
impl<Y, N: Why> From<Result<Y, N>> for Ruling<Y, N> {
    fn from(two: Result<Y, N>) -> Self {
        two.map_or_else(Self::No, Self::Yes)
    }
}
