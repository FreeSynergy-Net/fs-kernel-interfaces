//! One entry of an allow-list.
//!
//! Pattern: Value Object over a closed set - who an allow-list names, never by kind.

use fs_kernel_types::{PersonRef, TypeProblem};

use super::{ActorId, PersonActor};
use crate::ParticipantName;

/// Pattern: Value Object over a closed set - one entry of an allow-list: a person, or a seat BY NAME. An entry carries no kind: a seat
/// of any kind matches the entry that names it, and the kind is the door's fact about the actor, never part of who the list names
/// (a kind hidden in a name would be a type in a string). The variants never match each other.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ListedActor {
    /// A person.
    Person(PersonActor),
    /// A seat, by its participant name.
    Seat(ParticipantName),
}

impl ListedActor {
    /// A person entry; as [`ActorId::person`].
    ///
    /// # Errors
    /// `NotInList`: the art is not a person.
    pub fn person(who: PersonRef) -> Result<Self, TypeProblem> {
        match ActorId::person(who)? {
            ActorId::Person(person) => Ok(Self::Person(person)),
            _ => Err(TypeProblem::NotInList),
        }
    }

    /// A seat entry: the name only.
    #[must_use]
    pub fn seat(name: ParticipantName) -> Self {
        Self::Seat(name)
    }

    /// Whether this entry names `actor`: a person by reference, a seat by name (never by kind); never across the variants.
    #[must_use]
    pub fn matches(&self, actor: &ActorId) -> bool {
        match (self, actor) {
            (Self::Person(entry), ActorId::Person(who)) => entry == who,
            (Self::Seat(entry), ActorId::Seat { name, .. }) => entry == name,
            _ => false,
        }
    }
}

impl From<&ActorId> for ListedActor {
    /// The entry that names exactly this actor (a seat loses its kind).
    fn from(actor: &ActorId) -> Self {
        match actor {
            ActorId::Person(who) => Self::Person(who.clone()),
            ActorId::Seat { name, .. } => Self::Seat(name.clone()),
        }
    }
}
