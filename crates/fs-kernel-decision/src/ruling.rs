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
    /// One of the two ways to a result (the other is [`into_result`](Self::into_result)): `Some` only for yes. Fail-closed: nothing, not-yet and no give `None`.
    #[must_use]
    pub fn granted(self) -> Option<Y> {
        match self {
            Self::Yes(result) => Some(result),
            Self::No(_) | Self::Nothing | Self::NotYet(_) => None,
        }
    }

    /// Whether this is a yes, whatever the result.
    #[must_use]
    pub const fn is_yes(&self) -> bool {
        matches!(self, Self::Yes(_))
    }

    /// Whether this is a no, whatever the reason. Never a permission: a caller that lets something through asks `is_yes()` or
    /// uses [`into_result`](Self::into_result), because `!is_no()` also lets `Nothing` and `NotYet` through.
    #[must_use]
    pub const fn is_no(&self) -> bool {
        matches!(self, Self::No(_))
    }

    /// Whether this rule had no say. Never a permission: allow only on `is_yes()` or through [`into_result`](Self::into_result).
    #[must_use]
    pub const fn is_nothing(&self) -> bool {
        matches!(self, Self::Nothing)
    }

    /// Whether the decision is not made yet. Never a permission: allow only on `is_yes()` or through [`into_result`](Self::into_result).
    #[must_use]
    pub const fn is_not_yet(&self) -> bool {
        matches!(self, Self::NotYet(_))
    }

    /// The ruling as a `Result`: the yes passes with its result, and each of the three other answers becomes the error its own
    /// closure makes. THE place where a caller that must stop on anything but yes says what each stop is, so no caller matches
    /// the four answers itself.
    ///
    /// # Errors
    /// The error of `no`, `nothing` or `not_yet`, by the answer.
    pub fn into_result<E>(
        self,
        no: impl FnOnce(N) -> E,
        nothing: impl FnOnce() -> E,
        not_yet: impl FnOnce(Pending) -> E,
    ) -> Result<Y, E> {
        match self {
            Self::Yes(result) => Ok(result),
            Self::No(reason) => Err(no(reason)),
            Self::Nothing => Err(nothing()),
            Self::NotYet(pending) => Err(not_yet(pending)),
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
