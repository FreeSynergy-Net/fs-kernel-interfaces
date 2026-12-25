//! The positive bases of a guard: who passes.
//!
//! Pattern: Value Object over a closed set - each base NAMES who passes.

use super::GroupName;
use super::ListedActor;

/// Pattern: Value Object - a positive base: a statement that says WHO passes. There is no `Any`, `Everyone` or `True` base,
/// and an empty allow-list lets NOBODY pass (never "no list = all").
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PositiveRef {
    /// The actor is a human.
    Human,
    /// The actor is a person acting THEMSELVES, in person at the seat: no AI on the person's seat, no run, no module, no bot, no
    /// initiator but the person. The door answers it from the connection (`Context::in_person`) and from nothing a caller says.
    InPerson,
    /// The actor is a member of the group.
    MemberOf(GroupName),
    /// The actor is an ACTIVE member of the group (a blocked or suspended member loses this base itself).
    ActiveMemberOf(GroupName),
    /// The actor is one of these (an allow-list of persons and seats BY NAME, never by kind; the VARIANT matches first, so a seat named like a person is not
    /// that person; empty = nobody, refused when the guard is made).
    Listed(Vec<ListedActor>),
}

impl PositiveRef {
    /// Whether this base names somebody who can pass: false only for an empty allow-list (G2).
    #[must_use]
    pub fn names_who_passes(&self) -> bool {
        !matches!(self, Self::Listed(who) if who.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_types::CheckedName;

    use super::*;

    #[test]
    fn only_an_empty_allow_list_names_nobody() {
        let group = GroupName::parse("x").expect("a group");
        assert!(PositiveRef::Human.names_who_passes());
        assert!(PositiveRef::MemberOf(group.clone()).names_who_passes());
        assert!(PositiveRef::ActiveMemberOf(group).names_who_passes());
        assert!(!PositiveRef::Listed(Vec::new()).names_who_passes());
    }
}
