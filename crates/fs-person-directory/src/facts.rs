//! `PersonFactsAnswer`: the typed answer of the command `person.facts`.
//!
//! Pattern: Value Object (typed, parsed once at the outer edge; the producer's contract, the group side only imports it).
//!
//! It replaces the wire text `agent=<yes|no|unknown> supervised=<yes|no|unknown>`. Both facts are the decision
//! standard's three-way [`Answer`]: `Open` is "not known" and a consumer then treats the person like an AI (when in
//! doubt, no). The wire form is the schema struct `PersonFactsAnswer` (`people.capnp`), two `FactState` enums; the ONE
//! adapter between both is [`crate::facts_wire`].

use fs_kernel_decision::Answer;

/// Why a wire value was refused: a word of the enum `FactState` this version does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownFactState(pub u16);

impl std::fmt::Display for UnknownFactState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "person.facts: unknown answer word {}", self.0)
    }
}

impl std::error::Error for UnknownFactState {}

/// What the person module tells the group module about one person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonFactsAnswer {
    agent: Answer,
    supervised: Answer,
}

impl PersonFactsAnswer {
    /// Both facts given. Private: the HARD gate (CHECKLIST C-1/C-2b) means no public way to carry a `supervised` value.
    #[must_use]
    fn new(agent: Answer, supervised: Answer) -> Self {
        Self { agent, supervised }
    }

    /// The answer a producer gives while the seat rule is not in force (HARD gate, CHECKLIST C-1): `agent` as
    /// known, `supervised` never a value (`Open`). The ONE place that holds this rule; delete it only with the
    /// seat rule.
    #[must_use]
    pub fn until_seat_rule(agent: Answer) -> Self {
        Self::new(agent, Answer::Open)
    }

    /// Nothing is known: both `Open`.
    #[must_use]
    pub fn unknown() -> Self {
        Self::new(Answer::Open, Answer::Open)
    }

    /// Whether the person is an AI (`Yes`), a human (`No`) or not known (`Open`).
    #[must_use]
    pub fn agent(&self) -> Answer {
        self.agent
    }

    /// Whether the person is supervised; `Open` = no value.
    #[must_use]
    pub fn supervised(&self) -> Answer {
        self.supervised
    }
}
