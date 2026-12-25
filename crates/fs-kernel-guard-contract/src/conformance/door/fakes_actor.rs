//! The in-memory facts, floor and mark source the rows of the door run against.
//!
//! Pattern: Fake (facts with switches for human, membership and revocation).

use std::sync::Mutex;

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use crate::door::{
    ActorFacts, ActorsFloor, FactsFailure, HighWaterMark, OperatorRef, PositiveRef, Target,
};
use crate::door::{ActorId, ListedActor, MarkReadError, MarkSource};

/// Pattern: Fake - the facts about one participant: human or not, and in every group until a revision (a revoke).
pub struct FakeFacts {
    actor: ActorId,
    human: Answer,
    in_person: Answer,
    member_until: Option<u64>,
    failing: Option<FactsFailure>,
    panics: bool,
}

impl FakeFacts {
    /// A human who is a member of every group, with no failure.
    #[must_use]
    pub fn human(actor: ActorId) -> Self {
        Self {
            actor,
            human: Answer::Yes,
            in_person: Answer::Yes,
            member_until: None,
            failing: None,
            panics: false,
        }
    }

    /// An AI: not human, not a member of anything.
    #[must_use]
    pub fn ai(actor: ActorId) -> Self {
        Self {
            human: Answer::No,
            in_person: Answer::No,
            member_until: Some(0),
            ..Self::human(actor)
        }
    }

    /// The door answers `answer` to "in person" (a run mark, an AI on the seat, a bot, a module or unknown initiator, another
    /// person's connection all give `No`; a fact it cannot tell gives `Open`).
    #[must_use]
    pub fn in_person(self, answer: Answer) -> Self {
        Self {
            in_person: answer,
            ..self
        }
    }

    /// The membership ends at `revision` (a revoke): at that revision and after, no group holds.
    #[must_use]
    pub fn revoked_at(self, revision: u64) -> Self {
        Self {
            member_until: Some(revision),
            ..self
        }
    }

    /// Reading a fact fails with `failure`.
    #[must_use]
    pub fn unreadable(self, failure: FactsFailure) -> Self {
        Self {
            failing: Some(failure),
            ..self
        }
    }

    /// Reading a fact panics.
    #[must_use]
    pub fn panicking(self) -> Self {
        Self {
            panics: true,
            ..self
        }
    }
}

impl ActorFacts for FakeFacts {
    fn actor(&self) -> &ActorId {
        &self.actor
    }

    fn holds(&self, rev: Revision, base: &PositiveRef) -> Result<Answer, FactsFailure> {
        assert!(!self.panics, "the fake facts panic on purpose");
        if let Some(failure) = self.failing {
            return Err(failure);
        }
        let member = |until: Option<u64>| match until {
            Some(until) if rev.number() >= until => Answer::No,
            _ => Answer::Yes,
        };
        Ok(match base {
            PositiveRef::Human => self.human,
            PositiveRef::InPerson => self.in_person,
            PositiveRef::MemberOf(_) | PositiveRef::ActiveMemberOf(_) => {
                if self.human == Answer::Yes {
                    member(self.member_until)
                } else {
                    Answer::No
                }
            }
            _ => Answer::No,
        })
    }
}

/// Pattern: Fake - the compiled actors floor: a person passes only if released; a seat is judged by its kind (an AI that is not released
/// is refused, every other seat passes). A seat counts as released by NAME.
pub struct FakeFloor {
    operator: OperatorRef,
    released: Vec<ActorId>,
}

impl FakeFloor {
    /// A floor that releases exactly `released`.
    #[must_use]
    pub fn releasing(operator: OperatorRef, released: Vec<ActorId>) -> Self {
        Self { operator, released }
    }
}

impl ActorsFloor for FakeFloor {
    fn operator(&self) -> &OperatorRef {
        &self.operator
    }

    fn judge(&self, _: Revision, _: &Target, actor: &ActorId) -> Result<Answer, FactsFailure> {
        let released = self
            .released
            .iter()
            .any(|who| ListedActor::from(who).matches(actor));
        Ok(match actor {
            ActorId::Seat { kind, .. } => kind.floor_says(released),
            _ if released => Answer::Yes,
            _ => Answer::No,
        })
    }
}

/// Pattern: Fake - the read-only source of the mark: it holds a mark (or a read error) and counts how often it was read. The test
/// sets it the way the host's owner-only file would change; the evaluator never writes it.
pub struct FakeMarkSource {
    held: Mutex<Result<HighWaterMark, MarkReadError>>,
    reads: std::sync::atomic::AtomicUsize,
}

impl FakeMarkSource {
    /// A source that holds `mark`.
    #[must_use]
    pub fn holding(mark: HighWaterMark) -> Self {
        Self {
            held: Mutex::new(Ok(mark)),
            reads: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// The host wrote `mark`.
    pub fn set(&self, mark: HighWaterMark) {
        *self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Ok(mark);
    }

    /// The file cannot be read from now on.
    pub fn fail(&self, error: MarkReadError) {
        *self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Err(error);
    }

    /// How many times the mark was read.
    #[must_use]
    pub fn reads(&self) -> usize {
        self.reads.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl MarkSource for FakeMarkSource {
    fn mark(&self) -> Result<HighWaterMark, MarkReadError> {
        self.reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}
