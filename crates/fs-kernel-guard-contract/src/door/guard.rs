//! The guard: a filter in security mode.
//!
//! Pattern: Specification as a Composite, SEALED - the only constructors check, there is no extension point.

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use super::{
    ActorFacts, Connective, FactsFailure, GuardBounds, GuardProblem, GuardTree, PositiveRef,
    StoredActor, StoredBase, StoredTree,
};

/// Pattern: Specification (sealed) - a guard: positive bases joined by AND, OR and "at least k of n", answering the three values.
/// Allow-list only: there is no NOT, so gaining a positive fact never takes a pass away (monotone), and an exclusion is a base
/// that is lost (a blocked member leaves the positive base itself).
///
/// [`Guard::new`] (and its twins [`bounded`](Self::bounded) and [`from_stored`](Self::from_stored)) is the ONLY way to make
/// one and the ONE validator: the workflow module calls it at make time, the door again at load. The type has a private
/// field and no trait to implement: security mode is a type, not a flag that data could switch off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    tree: GuardTree,
}

impl Guard {
    /// A guard of `tree` under the default [`GuardBounds`].
    ///
    /// # Errors
    /// [`GuardProblem`]: an empty list, `k = 0` or `k > n`, an empty allow-list, a tree over the bound, or an OR branch with
    /// no positive base.
    pub fn new(tree: GuardTree) -> Result<Self, GuardProblem> {
        Self::bounded(tree, &GuardBounds::default())
    }

    /// A guard of `tree` under `bounds`.
    ///
    /// # Errors
    /// As [`new`](Self::new).
    pub fn bounded(tree: GuardTree, bounds: &GuardBounds) -> Result<Self, GuardProblem> {
        check(&tree, bounds, 1, &mut 0)?;
        if !every_branch_positive(&tree) {
            return Err(GuardProblem::BranchWithoutPositive);
        }
        Ok(Self { tree })
    }

    /// A guard from the untyped stored form: a NOT, XOR, NAND, NOR, implication or deny-list anywhere refuses the whole guard.
    ///
    /// # Errors
    /// [`GuardProblem::ForbiddenConnective`], or any problem of [`bounded`](Self::bounded) (the depth is checked while the
    /// stored tree is walked, so a very deep one is refused before it is copied).
    pub fn from_stored(stored: &StoredTree, bounds: &GuardBounds) -> Result<Self, GuardProblem> {
        Self::bounded(typed(stored, bounds, 1, &mut 0)?, bounds)
    }

    /// Whether this guard fits `bounds` (a guard made under wider bounds may not): the evaluator re-checks what a registry hands over.
    #[must_use]
    pub fn fits(&self, bounds: &GuardBounds) -> bool {
        check(&self.tree, bounds, 1, &mut 0).is_ok()
    }

    /// The stored form of this guard (canonical text, with a variant tag per actor): what the workflow module writes. Loading it
    /// again gives an equal guard ([`from_stored`](Self::from_stored)).
    #[must_use]
    pub fn to_stored(&self) -> StoredTree {
        stored_of(&self.tree)
    }

    /// The tree, read only.
    #[must_use]
    pub fn tree(&self) -> &GuardTree {
        &self.tree
    }

    /// The answer of this guard for the actor of `facts`, read at `rev`: pure. Without NOT it is monotone.
    ///
    /// # Errors
    /// [`FactsFailure`] of the first fact that could not be read: the door refuses.
    pub fn judge(&self, rev: Revision, facts: &dyn ActorFacts) -> Result<Answer, FactsFailure> {
        judge(&self.tree, rev, facts)
    }
}

/// The typed copy of a stored tree, or the first connective a guard must never have. Depth, node count and the length of an
/// allow-list are bounded WHILE converting, so a huge stored tree or list is refused before it is built.
fn typed(
    stored: &StoredTree,
    bounds: &GuardBounds,
    depth: usize,
    nodes: &mut usize,
) -> Result<GuardTree, GuardProblem> {
    if depth > bounds.max_depth() {
        return Err(GuardProblem::TooDeep);
    }
    *nodes += 1;
    if *nodes > bounds.max_nodes() {
        return Err(GuardProblem::TooLarge);
    }
    let mut parts = |list: &[StoredTree]| -> Result<Vec<GuardTree>, GuardProblem> {
        let mut typed_parts = Vec::new();
        for part in list {
            typed_parts.push(typed(part, bounds, depth + 1, nodes)?);
        }
        Ok(typed_parts)
    };
    match stored {
        StoredTree::And(list) => Ok(GuardTree::And(parts(list)?)),
        StoredTree::Or(list) => Ok(GuardTree::Or(parts(list)?)),
        StoredTree::AtLeast { k, of } => Ok(GuardTree::AtLeast {
            k: *k,
            of: parts(of)?,
        }),
        StoredTree::Leaf(StoredBase::Listed(who)) if who.len() > bounds.max_listed() => {
            Err(GuardProblem::ListTooLong)
        }
        StoredTree::Leaf(base) => Ok(GuardTree::Leaf(base_of(base)?)),
        StoredTree::Not(_) => Err(GuardProblem::ForbiddenConnective(Connective::Not)),
        StoredTree::Xor(_) => Err(GuardProblem::ForbiddenConnective(Connective::Xor)),
        StoredTree::Nand(_) => Err(GuardProblem::ForbiddenConnective(Connective::Nand)),
        StoredTree::Nor(_) => Err(GuardProblem::ForbiddenConnective(Connective::Nor)),
        StoredTree::Implies(..) => Err(GuardProblem::ForbiddenConnective(Connective::Implies)),
        StoredTree::DenyList(_) => Err(GuardProblem::ForbiddenConnective(Connective::DenyList)),
    }
}

/// A stored base as a typed one: every stored actor is parsed ONCE here; an unknown kind or a bad part refuses the guard.
fn base_of(base: &StoredBase) -> Result<PositiveRef, GuardProblem> {
    Ok(match base {
        StoredBase::Human => PositiveRef::Human,
        StoredBase::InPerson => PositiveRef::InPerson,
        StoredBase::MemberOf(group) => PositiveRef::MemberOf(group.clone()),
        StoredBase::ActiveMemberOf(group) => PositiveRef::ActiveMemberOf(group.clone()),
        StoredBase::Listed(who) => PositiveRef::Listed(
            who.iter()
                .map(StoredActor::parse)
                .collect::<Result<_, _>>()?,
        ),
    })
}

/// The stored form of a typed tree.
fn stored_of(tree: &GuardTree) -> StoredTree {
    let all = |parts: &[GuardTree]| parts.iter().map(stored_of).collect();
    match tree {
        GuardTree::And(parts) => StoredTree::And(all(parts)),
        GuardTree::Or(parts) => StoredTree::Or(all(parts)),
        GuardTree::AtLeast { k, of } => StoredTree::AtLeast { k: *k, of: all(of) },
        GuardTree::Leaf(base) => StoredTree::Leaf(match base {
            PositiveRef::Human => StoredBase::Human,
            PositiveRef::InPerson => StoredBase::InPerson,
            PositiveRef::MemberOf(group) => StoredBase::MemberOf(group.clone()),
            PositiveRef::ActiveMemberOf(group) => StoredBase::ActiveMemberOf(group.clone()),
            PositiveRef::Listed(who) => {
                StoredBase::Listed(who.iter().map(StoredActor::of).collect())
            }
        }),
    }
}

/// The shape checks, walking once; depth and node count are checked on the way down so a huge tree is not walked to the end.
fn check(
    tree: &GuardTree,
    bounds: &GuardBounds,
    depth: usize,
    nodes: &mut usize,
) -> Result<(), GuardProblem> {
    if depth > bounds.max_depth() {
        return Err(GuardProblem::TooDeep);
    }
    *nodes += 1;
    if *nodes > bounds.max_nodes() {
        return Err(GuardProblem::TooLarge);
    }
    let all = |parts: &[GuardTree], nodes: &mut usize| -> Result<(), GuardProblem> {
        parts
            .iter()
            .try_for_each(|part| check(part, bounds, depth + 1, nodes))
    };
    match tree {
        GuardTree::And(parts) | GuardTree::Or(parts) if parts.is_empty() => {
            Err(GuardProblem::EmptyList)
        }
        GuardTree::And(parts) | GuardTree::Or(parts) => all(parts, nodes),
        GuardTree::AtLeast { of, .. } if of.is_empty() => Err(GuardProblem::EmptyList),
        GuardTree::AtLeast { k: 0, .. } => Err(GuardProblem::ThresholdZero),
        GuardTree::AtLeast { k, of } if k > &of.len() => Err(GuardProblem::ThresholdTooLarge),
        GuardTree::AtLeast { of, .. } => all(of, nodes),
        GuardTree::Leaf(PositiveRef::Listed(who)) if who.len() > bounds.max_listed() => {
            Err(GuardProblem::ListTooLong)
        }
        GuardTree::Leaf(base) if base.names_who_passes() => Ok(()),
        GuardTree::Leaf(_) => Err(GuardProblem::EmptyAllowList),
    }
}

/// G1 on the normal form: every OR branch holds a positive base. Without NOT a branch of the OR-of-ANDs form is a set of
/// leaves, each positive by type, so this walks the leaves (the check is kept so a base that names nobody can never slip in).
fn every_branch_positive(tree: &GuardTree) -> bool {
    match tree {
        GuardTree::And(parts) | GuardTree::Or(parts) => parts.iter().all(every_branch_positive),
        GuardTree::AtLeast { of, .. } => of.iter().all(every_branch_positive),
        GuardTree::Leaf(base) => base.names_who_passes(),
    }
}

fn judge(tree: &GuardTree, rev: Revision, facts: &dyn ActorFacts) -> Result<Answer, FactsFailure> {
    match tree {
        GuardTree::Leaf(PositiveRef::Listed(who)) => {
            Ok(if who.iter().any(|entry| entry.matches(facts.actor())) {
                Answer::Yes
            } else {
                Answer::No
            })
        }
        GuardTree::Leaf(base) => facts.holds(rev, base),
        GuardTree::And(parts) => parts.iter().try_fold(Answer::Yes, |so_far, part| {
            judge(part, rev, facts).map(|next| so_far.and(next))
        }),
        GuardTree::Or(parts) => parts.iter().try_fold(Answer::No, |so_far, part| {
            judge(part, rev, facts).map(|next| so_far.or(next))
        }),
        GuardTree::AtLeast { k, of } => {
            let (mut yes, mut open) = (0, 0);
            for part in of {
                match judge(part, rev, facts)? {
                    Answer::Yes => yes += 1,
                    Answer::Open => open += 1,
                    Answer::No => {}
                }
            }
            Ok(if yes >= *k {
                Answer::Yes
            } else if yes + open < *k {
                Answer::No
            } else {
                Answer::Open
            })
        }
    }
}

#[cfg(test)]
mod tests;
