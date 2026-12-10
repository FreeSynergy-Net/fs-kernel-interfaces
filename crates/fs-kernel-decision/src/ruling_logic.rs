//! The logic over the four answers; every combinator, sync or async, calls it from here.
//!
//! Pattern: Result Object - the object that carries an answer also knows how two answers go together.

use crate::{Contrary, Reasons, Ruling};

impl<Y, N> Ruling<Y, N> {
    /// AND. A no wins (the left one first); else a side with no say makes the whole nothing (waiting for the other one
    /// cannot make it a yes); else a not-yet stays, with everything either one waits for; two yes give one, their
    /// results put together by `join`.
    ///
    /// [`answer`](Ruling::answer) agrees with [`Answer::and`](crate::Answer::and) for every pair.
    pub fn and(self, other: Self, join: impl FnOnce(Y, Y) -> Y) -> Self {
        match (self, other) {
            (Self::No(reason), _) | (_, Self::No(reason)) => Self::No(reason),
            (Self::Nothing, _) | (_, Self::Nothing) => Self::Nothing,
            (Self::NotYet(left), Self::NotYet(right)) => Self::NotYet(left.and(right)),
            (Self::NotYet(pending), Self::Yes(_)) | (Self::Yes(_), Self::NotYet(pending)) => {
                Self::NotYet(pending)
            }
            (Self::Yes(left), Self::Yes(right)) => Self::Yes(join(left, right)),
        }
    }

    /// OR. A yes wins (the left one first); else a not-yet stays, with everything either one waits for (it may still say
    /// yes); else a side with no say makes the whole nothing; two no give one, their reasons put together by `join`.
    ///
    /// [`answer`](Ruling::answer) agrees with [`Answer::or`](crate::Answer::or) for every pair.
    pub fn or(self, other: Self, join: impl FnOnce(N, N) -> N) -> Self {
        match (self, other) {
            (Self::Yes(result), _) | (_, Self::Yes(result)) => Self::Yes(result),
            (Self::NotYet(left), Self::NotYet(right)) => Self::NotYet(left.and(right)),
            (Self::NotYet(pending), _) | (_, Self::NotYet(pending)) => Self::NotYet(pending),
            (Self::Nothing, _) | (_, Self::Nothing) => Self::Nothing,
            (Self::No(left), Self::No(right)) => Self::No(join(left, right)),
        }
    }

    /// NOT. The reason of a no becomes the result; the result of a yes becomes the reason ([`Contrary`]). Nothing and
    /// not-yet stay: a negation never turns silence or waiting into a yes.
    #[allow(clippy::should_implement_trait)] // four answers: `std::ops::Not` would suggest a boolean
    pub fn not(self) -> Ruling<N, Contrary<Y>> {
        match self {
            Self::Yes(result) => Ruling::No(Contrary::new(result)),
            Self::No(reason) => Ruling::Yes(reason),
            Self::Nothing => Ruling::Nothing,
            Self::NotYet(pending) => Ruling::NotYet(pending),
        }
    }

    /// The result to go on with, or the ruling that ends a pipe here (with the reason type of the whole pipe).
    pub(crate) fn onward<Z>(self) -> Result<Y, Ruling<Z, N>> {
        match self {
            Self::Yes(result) => Ok(result),
            Self::No(reason) => Err(Ruling::No(reason)),
            Self::Nothing => Err(Ruling::Nothing),
            Self::NotYet(pending) => Err(Ruling::NotYet(pending)),
        }
    }

    pub(crate) fn is_yes(&self) -> bool {
        matches!(self, Self::Yes(_))
    }

    pub(crate) fn is_no(&self) -> bool {
        matches!(self, Self::No(_))
    }

    pub(crate) fn is_nothing(&self) -> bool {
        matches!(self, Self::Nothing)
    }
}

impl<Y, N> Ruling<Y, Reasons<N>> {
    /// The collecting AND: two no give one that carries every reason of both, the left ones first
    /// ([`Reasons::join`]). Every other pair answers exactly as [`and`](Ruling::and), which keeps one reason only.
    ///
    /// Both sides have to be asked for this: a composite that stops at the first no has nothing to collect.
    pub fn and_keeping(self, other: Self, join_yes: impl FnOnce(Y, Y) -> Y) -> Self {
        match (self, other) {
            (Self::No(left), Self::No(right)) => Self::No(left.join(right)),
            (left, right) => left.and(right, join_yes),
        }
    }
}
