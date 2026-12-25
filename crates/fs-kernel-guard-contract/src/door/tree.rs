//! The condition tree of a guard, and the untyped stored form.
//!
//! Pattern: Composite over a CLOSED enum - what cannot be written is not in the enum.

use super::{GroupName, PositiveRef, StoredActor};

/// Pattern: Composite - the condition tree of a [`Guard`](super::Guard): `And`, `Or`, the positive threshold `AtLeast` ("k of n")
/// and a positive leaf. There is NO `Not` node and no XOR, NAND, NOR or implication (each hides a NOT: a guard may only use
/// connectives where gaining a positive fact never takes a pass away). The enum is closed on purpose: a new connective is a
/// breaking release and a new ruling. It is a DIFFERENT type from any filter tree that has NOT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardTree {
    /// Every part holds; at least one part.
    And(Vec<GuardTree>),
    /// At least one part holds; at least one part.
    Or(Vec<GuardTree>),
    /// At least `k` of the parts hold: `1 <= k <= of.len()`.
    AtLeast {
        /// How many must hold.
        k: usize,
        /// The parts.
        of: Vec<GuardTree>,
    },
    /// One positive base.
    Leaf(PositiveRef),
}

/// Pattern: Composite - the UNTYPED form a stored guard has before it is checked: everything a filter tree may hold, including
/// the connectives a guard must never have. [`Guard::from_stored`](super::Guard::from_stored) turns it into a guard or refuses it.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredTree {
    /// As [`GuardTree::And`].
    And(Vec<StoredTree>),
    /// As [`GuardTree::Or`].
    Or(Vec<StoredTree>),
    /// As [`GuardTree::AtLeast`].
    AtLeast {
        /// How many must hold.
        k: usize,
        /// The parts.
        of: Vec<StoredTree>,
    },
    /// As [`GuardTree::Leaf`].
    Leaf(StoredBase),
    /// NOT: refused at load.
    Not(Box<StoredTree>),
    /// Exclusive or: refused at load.
    Xor(Vec<StoredTree>),
    /// NAND: refused at load.
    Nand(Vec<StoredTree>),
    /// NOR: refused at load.
    Nor(Vec<StoredTree>),
    /// Implication: refused at load.
    Implies(Box<StoredTree>, Box<StoredTree>),
    /// A deny-list: refused at load.
    DenyList(Vec<StoredActor>),
}

/// Pattern: Value Object - a base as a STORED guard writes it: the same bases as [`PositiveRef`], but an allow-list holds
/// [`StoredActor`]s (a variant tag and text), parsed once when the guard is loaded.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredBase {
    /// As [`PositiveRef::Human`].
    Human,
    /// As [`PositiveRef::InPerson`].
    InPerson,
    /// As [`PositiveRef::MemberOf`].
    MemberOf(GroupName),
    /// As [`PositiveRef::ActiveMemberOf`].
    ActiveMemberOf(GroupName),
    /// As [`PositiveRef::Listed`], with stored actors.
    Listed(Vec<StoredActor>),
}
