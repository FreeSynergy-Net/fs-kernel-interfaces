//! The digest of the bound guard set.
//!
//! Pattern: Canonical Form - one stable text per set, measured by the workspace's one SHA-256.

use fs_kernel_signing::Digest;

use super::{
    GuardBody, GuardRef, GuardTree, ListedActor, PositiveRef, StoredActor, StoredBase, StoredTree,
};

/// The SHA-256 of the bound guard set in its canonical form: every guard as one line (family, kind, instance, level, body), the
/// lines sorted, so the order a store lists them in does not matter, but ANY change does (a removed guard, a looser guard in the
/// place of another at the same count, a changed list). A registry exposes it next to its revision and count
/// ([`GuardRegistry::digest`](super::GuardRegistry::digest)); the mark of the caller holds it.
#[must_use]
pub fn guard_set_digest(guards: &[GuardRef]) -> Digest {
    let mut lines: Vec<String> = guards.iter().map(line).collect();
    lines.sort();
    Digest::of(lines.join("\n").as_bytes())
}

fn line(bound: &GuardRef) -> String {
    let body = match bound.body() {
        GuardBody::Tree(guard) => format!("tree:{}", tree(guard.tree())),
        GuardBody::Stored(stored) => format!("stored:{}", stored_tree(stored)),
        GuardBody::UnknownKind => "unknown".to_owned(),
    };
    format!(
        "{:?}|{}|{}|{:?}|{body}",
        bound.family(),
        bound.operator().kind(),
        bound.operator().instance(),
        bound.level()
    )
}

fn list(parts: &[GuardTree]) -> String {
    parts.iter().map(tree).collect::<Vec<_>>().join(",")
}

fn actor(who: &ListedActor) -> String {
    match StoredActor::of(who) {
        StoredActor::Person { id } => format!("person:{id}"),
        StoredActor::Seat(name) => format!("seat:{name}"),
        StoredActor::Unknown { tag } => format!("unknown:{tag}"),
    }
}

fn actors(who: &[String]) -> String {
    let mut who = who.to_vec();
    who.sort();
    who.join(",")
}

fn base(base: &PositiveRef) -> String {
    match base {
        PositiveRef::Human => "human".to_owned(),
        PositiveRef::InPerson => "in-person".to_owned(),
        PositiveRef::MemberOf(group) => format!("member({group})"),
        PositiveRef::ActiveMemberOf(group) => format!("active({group})"),
        PositiveRef::Listed(who) => {
            let who: Vec<String> = who.iter().map(actor).collect();
            format!("listed({})", actors(&who))
        }
    }
}

fn stored_actor(who: &StoredActor) -> String {
    match who {
        StoredActor::Person { id } => format!("person:{id}"),
        StoredActor::Seat(name) => format!("seat:{name}"),
        StoredActor::Unknown { tag } => format!("unknown:{tag}"),
    }
}

fn stored_base(base: &StoredBase) -> String {
    match base {
        StoredBase::Human => "human".to_owned(),
        StoredBase::InPerson => "in-person".to_owned(),
        StoredBase::MemberOf(group) => format!("member({group})"),
        StoredBase::ActiveMemberOf(group) => format!("active({group})"),
        StoredBase::Listed(who) => {
            let who: Vec<String> = who.iter().map(stored_actor).collect();
            format!("listed({})", actors(&who))
        }
    }
}

fn tree(tree: &GuardTree) -> String {
    match tree {
        GuardTree::And(parts) => format!("and({})", list(parts)),
        GuardTree::Or(parts) => format!("or({})", list(parts)),
        GuardTree::AtLeast { k, of } => format!("atleast({k};{})", list(of)),
        GuardTree::Leaf(leaf) => base(leaf),
    }
}

fn stored_list(parts: &[StoredTree]) -> String {
    parts.iter().map(stored_tree).collect::<Vec<_>>().join(",")
}

fn stored_tree(stored: &StoredTree) -> String {
    match stored {
        StoredTree::And(parts) => format!("and({})", stored_list(parts)),
        StoredTree::Or(parts) => format!("or({})", stored_list(parts)),
        StoredTree::AtLeast { k, of } => format!("atleast({k};{})", stored_list(of)),
        StoredTree::Leaf(leaf) => stored_base(leaf),
        StoredTree::Not(inner) => format!("not({})", stored_tree(inner)),
        StoredTree::Xor(parts) => format!("xor({})", stored_list(parts)),
        StoredTree::Nand(parts) => format!("nand({})", stored_list(parts)),
        StoredTree::Nor(parts) => format!("nor({})", stored_list(parts)),
        StoredTree::Implies(a, b) => format!("implies({};{})", stored_tree(a), stored_tree(b)),
        StoredTree::DenyList(who) => {
            let who: Vec<String> = who.iter().map(stored_actor).collect();
            format!("deny({})", who.join(","))
        }
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_decision::OperatorKind;
    use fs_kernel_types::CheckedName;

    use super::*;
    use crate::door::{BindingLevel, Guard, GuardFamily, InstanceName, OperatorRef};

    fn bound(instance: &str, tree: GuardTree) -> GuardRef {
        GuardRef::new(
            OperatorRef::new(
                OperatorKind::fixed("guard.actors"),
                InstanceName::parse(instance).expect("an instance"),
            ),
            GuardFamily::Actors,
            BindingLevel::Kind,
            GuardBody::Tree(Guard::new(tree).expect("a guard")),
        )
    }

    #[test]
    fn the_order_does_not_matter_but_every_change_does() {
        let human = || GuardTree::Leaf(PositiveRef::Human);
        let (a, b) = (bound("a", human()), bound("b", human()));
        assert_eq!(
            guard_set_digest(&[a.clone(), b.clone()]),
            guard_set_digest(&[b.clone(), a.clone()])
        );
        assert_ne!(
            guard_set_digest(std::slice::from_ref(&a)),
            guard_set_digest(&[a.clone(), b])
        );
        let looser = bound("a", GuardTree::Or(vec![human(), human()]));
        assert_ne!(guard_set_digest(&[a]), guard_set_digest(&[looser]));
    }
}
