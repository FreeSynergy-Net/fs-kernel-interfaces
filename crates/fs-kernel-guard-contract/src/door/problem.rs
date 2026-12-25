//! Why a guard cannot be made.
//!
//! Pattern: Value Object over a closed set (an error catalog).

use std::fmt;

/// A connective a guard must never have.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connective {
    /// NOT.
    Not,
    /// Exclusive or.
    Xor,
    /// NAND.
    Nand,
    /// NOR.
    Nor,
    /// Implication.
    Implies,
    /// A deny-list (a NOT over a list).
    DenyList,
}

/// Pattern: Value Object - why [`Guard::new`](super::Guard::new) or [`Guard::from_stored`](super::Guard::from_stored) refuses a tree.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardProblem {
    /// An `And` or an `Or` with no part, or an `AtLeast` over no part.
    EmptyList,
    /// `AtLeast` with `k = 0`: it would pass everybody.
    ThresholdZero,
    /// `AtLeast` with `k` above the number of parts: it could never pass.
    ThresholdTooLarge,
    /// An empty allow-list: nobody can pass (G2).
    EmptyAllowList,
    /// The tree is deeper than the bound.
    TooDeep,
    /// The tree has more nodes than the bound.
    TooLarge,
    /// An OR branch with no positive base (G1).
    BranchWithoutPositive,
    /// A stored actor has a tag this build does not know: the whole guard is refused.
    UnknownActor,
    /// A stored actor does not parse (a bad person id, a bad seat name).
    BadActor,
    /// An allow-list is longer than the bound.
    ListTooLong,
    /// A seat names a kind the actor kinds data does not know.
    UnknownSeatKind,
    /// The stored form holds a connective a guard must never have.
    ForbiddenConnective(Connective),
}

impl fmt::Display for GuardProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyList => f.write_str("a list of parts is empty"),
            Self::ThresholdZero => f.write_str("`at least k` with k = 0 would pass everybody"),
            Self::ThresholdTooLarge => f.write_str("`at least k` with k above n could never pass"),
            Self::EmptyAllowList => f.write_str("an empty allow-list lets nobody pass"),
            Self::TooDeep => f.write_str("the tree is deeper than the bound"),
            Self::UnknownActor => f.write_str("a stored actor has an unknown kind"),
            Self::BadActor => f.write_str("a stored actor does not parse"),
            Self::UnknownSeatKind => {
                f.write_str("a seat names a kind the kinds data does not know")
            }
            Self::ListTooLong => f.write_str("an allow-list is longer than the bound"),
            Self::TooLarge => f.write_str("the tree has more nodes than the bound"),
            Self::BranchWithoutPositive => f.write_str("an OR branch has no positive base"),
            Self::ForbiddenConnective(which) => write!(f, "a guard has no {which:?}"),
        }
    }
}

impl std::error::Error for GuardProblem {}
