//! Who may send a command.
//!
//! Pattern: Specification - the audience of a command is one object that rules about a sender; the declaration says which
//! one (cut decision-standard: `Audience` takes the place of the flags `human_only` and `seat_only`). Deviation: today it knows
//! the three audiences the flags can say; the filter by actor kinds is added inside it, without changing who asks.

use fs_kernel_decision::{Decide, ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

use super::{Actor, CommandFacts, Context, Initiator};

/// Pattern: Specification - who may send one command. Its yes is necessary, never sufficient: the rules and the profile of
/// the seat are asked after it. No `Default`: an audience is always said, and none is open by silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Audience {
    who: Who,
}

/// The closed set of audiences; matched in ONE place, [`Audience::decide`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Who {
    Anyone,
    PeopleInPerson,
    ModuleSeats,
    NotAi,
}

impl Audience {
    /// Every sender the connection allows, also a bot and a run.
    #[must_use]
    pub const fn anyone() -> Self {
        Self { who: Who::Anyone }
    }

    /// Only a person at their own connection ([`Context::in_person`]): no bot, no run on a person's seat, and no AI seat on a person's connection.
    #[must_use]
    pub const fn people_in_person() -> Self {
        Self {
            who: Who::PeopleInPerson,
        }
    }

    /// Only a module's seat ([`Context::module_seat`]) that is no run: no person, no bot, no AI, no run, and nobody without a
    /// seat. The audience says WHICH sort may ask; which module may ask is the permit profile `seat.<provider>`.
    #[must_use]
    pub const fn module_seats() -> Self {
        Self {
            who: Who::ModuleSeats,
        }
    }

    /// Only a sender whose initiator is a person ([`Context::initiator`]): a person in person AND a run a person started. No AI
    /// seat, no run an AI started, no module seat, and nobody the door could not tell (`Unknown` fails closed). An AUDIENCE of
    /// the door, never a flag a module checks: the rights stay in the door.
    #[must_use]
    pub const fn not_ai() -> Self {
        Self { who: Who::NotAi }
    }

    /// The same audience with AI barred: where it is open to anyone it becomes [`Audience::not_ai`]; a narrower one stays as it is
    /// (`seat_only` > `human_only` > `not_ai` > anyone). The ONE place that precedence is written.
    #[must_use]
    pub const fn barring_ai(self) -> Self {
        match self.who {
            Who::Anyone => Self::not_ai(),
            _ => self,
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

    /// The audience of a declaration's flags: the ONE place the flags become an audience. `seat_only` wins (the narrower
    /// audience; a declaration never says both, it is refused). Named fields, so the two flags cannot be swapped.
    #[must_use]
    pub const fn from_flags(flags: AudienceFlags) -> Self {
        if flags.seat_only {
            Self::module_seats()
        } else {
            Self::from_human_only(flags.human_only)
        }
    }
}

/// Pattern: Value Object - the flags of a declaration that say who may send a command; named, never two bare booleans.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AudienceFlags {
    /// `human_only`: only a person at their own connection.
    pub human_only: bool,
    /// `seat_only`: only the seat of a module.
    pub seat_only: bool,
}

/// Pattern: Value Object - whether a declared command is open to an AI (and to a run an AI started); named, never a bare bool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AiAccess {
    /// No bar of its own: the audience of the other flags decides.
    #[default]
    Open,
    /// Barred: [`Audience::not_ai`] (where no narrower audience is declared).
    Barred,
}

/// Pattern: Strategy - something that says who may send it; asked instead of reading a flag.
pub trait HasAudience {
    /// Who may send it.
    fn audience(&self) -> Audience;
}

impl HasAudience for CommandFacts {
    fn audience(&self) -> Audience {
        let by_flags = Audience::from_flags(AudienceFlags {
            human_only: self.human_only,
            seat_only: self.seat_only,
        });
        match self.ai {
            AiAccess::Barred => by_flags.barring_ai(),
            AiAccess::Open => by_flags,
        }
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
pub struct NotForThisActor {
    code: &'static str,
}

/// The code of a sender that is not a person at their own connection.
const HUMAN_ONLY_CODE: &str = "human-only";
/// The code of a sender that is an AI, started by an AI, a module's seat or of an initiator nobody could tell.
pub const AI_NOT_ALLOWED_CODE: &str = "ai-not-allowed";
/// The code of a sender that is not the seat of a module.
const SEAT_ONLY_CODE: &str = "seat-only";

impl Why for NotForThisActor {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.code)
    }
}

/// Pattern: Strategy - why the audience of module seats says no: the command is only for the seat of a module. `forbidden`
/// 403, code `seat-only`. A person, a bot, an AI, a run and a connection without a seat all get this one answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SeatOnly;

impl Why for SeatOnly {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(SEAT_ONLY_CODE)
    }
}

impl Decide<Context> for Audience {
    type Yes = Admitted;
    type No = NotForThisActor;

    fn decide(&self, sender: &Context) -> Ruling<Admitted, NotForThisActor> {
        let yes = match self.who {
            Who::Anyone => true,
            Who::PeopleInPerson => sender.in_person(),
            // A seat that is a bot's and no run's: a person actor or a run that carries a seat stays out.
            Who::ModuleSeats => {
                sender.module_seat().is_some() && sender.actor() == Actor::Bot && !sender.in_a_run()
            }
            // The ONE reader of the initiator; only a person passes (a module, an AI and `Unknown` do not).
            Who::NotAi => sender.initiator() == Initiator::Person,
        };
        if yes {
            Ruling::Yes(Admitted)
        } else {
            Ruling::No(NotForThisActor {
                code: match self.who {
                    Who::ModuleSeats => SEAT_ONLY_CODE,
                    Who::NotAi => AI_NOT_ALLOWED_CODE,
                    Who::Anyone | Who::PeopleInPerson => HUMAN_ONLY_CODE,
                },
            })
        }
    }
}
