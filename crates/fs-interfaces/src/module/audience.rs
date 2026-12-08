//! Who may send a command.
//!
//! Pattern: Specification - the audience of a command is one object that rules about a sender; the declaration says which
//! one (cut decision-standard: `Audience` takes the place of the flag `human_only`). Deviation: today it knows the two
//! audiences the flag can say; the filter by actor kinds is added inside it, without changing who asks.

use fs_kernel_decision::{Decide, ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

use super::{CommandFacts, Context};

/// Pattern: Specification - who may send one command. Its yes is necessary, never sufficient: the rules and the profile of
/// the seat are asked after it. No `Default`: an audience is always said, and none is open by silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Audience {
    only_in_person: bool,
}

impl Audience {
    /// Every sender the connection allows, also a bot and a run.
    #[must_use]
    pub const fn anyone() -> Self {
        Self {
            only_in_person: false,
        }
    }

    /// Only a person at their own connection ([`Context::in_person`]): no bot, no run on a person's seat.
    #[must_use]
    pub const fn people_in_person() -> Self {
        Self {
            only_in_person: true,
        }
    }

    /// The audience of a declaration's flag `human_only`: the ONE place the flag becomes an audience.
    #[must_use]
    pub const fn from_human_only(human_only: bool) -> Self {
        if human_only {
            Self::people_in_person()
        } else {
            Self::anyone()
        }
    }
}

/// Pattern: Strategy - something that says who may send it; asked instead of reading a flag.
pub trait HasAudience {
    /// Who may send it.
    fn audience(&self) -> Audience;
}

impl HasAudience for CommandFacts {
    fn audience(&self) -> Audience {
        Audience::from_human_only(self.human_only)
    }
}

/// Pattern: Value Object - the yes of an [`Audience`]: this sender is among those who may send. It is no proof of a right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Admitted;

/// The word of the kind of problem.
const FORBIDDEN: &str = "forbidden";

/// The kind of problem of a sender outside the audience.
struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        FORBIDDEN
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// Pattern: Strategy - why an [`Audience`] says no: the command is not for this sort of sender. `forbidden` 403, code
/// `human-only` (what the wrapper has always answered).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NotForThisActor;

impl Why for NotForThisActor {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        const CODE: ReasonCode = ReasonCode::fixed("human-only");
        CODE
    }
}

impl Decide<Context> for Audience {
    type Yes = Admitted;
    type No = NotForThisActor;

    fn decide(&self, sender: &Context) -> Ruling<Admitted, NotForThisActor> {
        if !self.only_in_person || sender.in_person() {
            Ruling::Yes(Admitted)
        } else {
            Ruling::No(NotForThisActor)
        }
    }
}
