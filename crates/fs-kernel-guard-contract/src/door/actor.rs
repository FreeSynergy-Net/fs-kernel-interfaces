//! Who acts: a person or a seat, never a bare name.
//!
//! Pattern: Value Object over a closed set - the two kinds of actor cannot be mistaken for one another.

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference, TypeProblem};

use super::{GuardProblem, ListedActor, SeatKind};
use crate::ParticipantName;

/// Pattern: Value Object - a person as the door knows them: the canonical [`PersonRef`] (id [`Reference`] in its normal form, art
/// person), parsed ONCE. There is no field to set from outside: build it with [`ActorId::person`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonActor(PersonRef);

impl PersonActor {
    /// The person reference.
    #[must_use]
    pub fn person_ref(&self) -> &PersonRef {
        &self.0
    }
}

/// Pattern: Value Object over a closed set - the actor of a step: a person, or a seat (an AI or a bot: a [`ParticipantName`] and its
/// [`SeatKind`]). The variants never match each other: a seat named like a person is not that person, and the other way round. A
/// seat carries its kind as a fact of the door; an allow-list ([`ListedActor`]) names seats by name only. `non_exhaustive`: a
/// third variant may come, and a stored guard that names an unknown tag is refused at load (`UnknownActor`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActorId {
    /// A person, by the canonical person reference taken from the door's seat fact.
    Person(PersonActor),
    /// A seat: its participant name and its kind. Built only by the door ([`ActorId::seat_of`]).
    #[non_exhaustive]
    Seat {
        /// The participant name.
        name: ParticipantName,
        /// The kind of the seat, as the kinds data declares it.
        kind: SeatKind,
    },
}

impl ActorId {
    /// A person actor. By RULE only the door calls this with its seat fact; a caller's claim about who it is never reaches it.
    /// Building Person entries is legitimate in a `Listed` allow-list, in [`Guard::from_stored`](super::Guard::from_stored) and in the
    /// guard edit command. The rule is NOT sealed by type: it is audited by an entry of the tool's list (an audit, not a red gate).
    /// The value
    /// is already parsed (its id is a [`Reference`], normalised once), the frozen copy `abzug` is dropped (it is no part of who
    /// somebody is), and two spellings of one person are ONE actor.
    ///
    /// # Errors
    /// `NotInList`: the art is not [`PersonArt::Person`] (a profile, group or organization does not act).
    pub fn person(who: PersonRef) -> Result<Self, TypeProblem> {
        if who.art != PersonArt::Person {
            return Err(TypeProblem::NotInList);
        }
        Ok(Self::Person(PersonActor(PersonRef { abzug: None, ..who })))
    }

    /// A seat actor. Only the door builds one, from its seat fact; the kind is checked against the kinds data it holds, so a word
    /// the data does not know never becomes a seat. A caller's claim about what kind of seat it is never reaches this.
    ///
    /// # Errors
    /// [`GuardProblem::UnknownSeatKind`]: the directory does not know `kind`.
    pub fn seat_of(
        directory: &dyn fs_kernel_actor_kinds::KindDirectory,
        name: ParticipantName,
        kind: &fs_kernel_actor_kinds::ActorKindKey,
    ) -> Result<Self, GuardProblem> {
        Ok(Self::seat(name, SeatKind::resolve(directory, kind)?))
    }

    /// A seat actor from a kind that is already checked: crate-internal (the kit and the tests).
    #[must_use]
    pub(crate) fn seat(name: ParticipantName, kind: SeatKind) -> Self {
        Self::Seat { name, kind }
    }
}

/// Pattern: Value Object - an actor as a STORED guard writes it: a variant tag and the text of the parts, not parsed yet.
/// [`Guard::from_stored`](super::Guard::from_stored) parses it ONCE; an unknown tag or a part that does not parse refuses the
/// whole guard.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredActor {
    /// A person: the id text of the reference (any spelling the `Reference` normalisation accepts).
    Person {
        /// The id text.
        id: String,
    },
    /// A seat: the participant name. The stored form has NO kind: an allow-list matches seats by name only.
    Seat(String),
    /// A tag this build does not know (a newer writer, or an edit outside the editor): refused at load.
    Unknown {
        /// The tag as stored.
        tag: String,
    },
}

impl StoredActor {
    /// The stored form of a seat named `name`.
    #[must_use]
    pub fn seat(name: &str) -> Self {
        Self::Seat(name.to_owned())
    }

    /// The stored form of a person with the id text `id`.
    #[must_use]
    pub fn person(id: &str) -> Self {
        Self::Person { id: id.to_owned() }
    }

    /// Parse once: the entry, or the problem that refuses the guard.
    pub(crate) fn parse(&self) -> Result<ListedActor, GuardProblem> {
        match self {
            Self::Person { id } => {
                let id = Reference::parse(id).map_err(|_| GuardProblem::BadActor)?;
                let who = PersonRef {
                    id,
                    art: PersonArt::Person,
                    abzug: None,
                };
                ListedActor::person(who).map_err(|_| GuardProblem::BadActor)
            }
            Self::Seat(name) => {
                use fs_kernel_types::CheckedName as _;
                ParticipantName::parse(name)
                    .map(ListedActor::Seat)
                    .map_err(|_| GuardProblem::BadActor)
            }
            Self::Unknown { .. } => Err(GuardProblem::UnknownActor),
        }
    }

    /// The stored form of a parsed entry (the canonical text): names only, never a kind.
    pub(crate) fn of(entry: &ListedActor) -> Self {
        match entry {
            ListedActor::Person(who) => Self::Person {
                id: who.person_ref().id.canonical(),
            },
            ListedActor::Seat(name) => Self::Seat(name.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seat_named_like_a_person_is_not_that_person() {
        let seat = StoredActor::seat("ada").parse().expect("a seat");
        let person = StoredActor::person("urn:uuid:018f0000-0000-7000-8000-000000000001")
            .parse()
            .expect("a person");
        assert_ne!(seat, person);
    }

    #[test]
    fn two_spellings_of_one_person_are_one_actor() {
        let lower = StoredActor::person("urn:uuid:018f0000-0000-7000-8000-00000000000a");
        let upper = StoredActor::person("URN:UUID:018F0000-0000-7000-8000-00000000000A");
        assert_eq!(lower.parse(), upper.parse());
        assert!(lower.parse().is_ok());
    }

    #[test]
    fn only_a_person_art_acts_and_the_copy_is_dropped() {
        let id = Reference::parse("urn:uuid:018f0000-0000-7000-8000-000000000001").expect("an id");
        let group = PersonRef {
            id: id.clone(),
            art: PersonArt::Group,
            abzug: None,
        };
        assert!(ActorId::person(group).is_err());
    }

    #[test]
    fn an_unknown_tag_and_a_bad_part_refuse() {
        let unknown = StoredActor::Unknown {
            tag: "robot".to_owned(),
        };
        assert_eq!(unknown.parse(), Err(GuardProblem::UnknownActor));
        assert_eq!(
            StoredActor::seat("Not A Name").parse(),
            Err(GuardProblem::BadActor)
        );
        assert_eq!(
            StoredActor::person("not an iri").parse(),
            Err(GuardProblem::BadActor)
        );
    }

    #[test]
    fn the_stored_text_round_trips() {
        let actor = StoredActor::person("URN:UUID:018F0000-0000-7000-8000-00000000000A")
            .parse()
            .expect("a person");
        assert_eq!(StoredActor::of(&actor).parse(), Ok(actor));
    }
}
