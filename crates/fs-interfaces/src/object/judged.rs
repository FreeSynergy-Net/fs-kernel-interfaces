//! A condition seen as a decision.
//!
//! Pattern: Adapter - one object that makes a [`Condition`] usable where a
//! [`DecideAsync`](crate::decision::DecideAsync) is wanted. No blanket impl: the trait of the standard is foreign here.

use fs_kernel_decision::{
    Answer, DecideAsync, Deciding, Needed, Pending, ProblemKind, ReasonCode, Ruling, Status, Why,
};

use super::{Condition, ConditionAsk, Keyed};

/// The word of the kind and of the code.
const NOT_MET: &str = "condition-not-met";

/// The kind of problem of a condition that answered no.
struct ConditionNotMet;

impl Keyed for ConditionNotMet {
    fn key(&self) -> &'static str {
        NOT_MET
    }
}

impl ProblemKind for ConditionNotMet {
    fn status(&self) -> Status {
        const CONFLICT: Status = Status::fixed(409);
        CONFLICT
    }
}

/// Pattern: Value Object - the result of a yes: the condition held. It carries no right and is no go-ahead; that stays
/// [`Cleared`](super::Cleared).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fulfilled;

/// Pattern: Strategy - why a judged condition says no: it is not met (`condition-not-met`, 409).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unfulfilled;

impl Why for Unfulfilled {
    fn kind(&self) -> &'static dyn ProblemKind {
        &ConditionNotMet
    }

    fn code(&self) -> ReasonCode {
        const CODE: ReasonCode = ReasonCode::fixed(NOT_MET);
        CODE
    }
}

/// The three answers as rulings. `Open` is "not yet, the facts could not be read": never a yes, and not silence either.
fn ruling(answer: Answer) -> Ruling<Fulfilled, Unfulfilled> {
    match answer {
        Answer::Yes => Ruling::Yes(Fulfilled),
        Answer::No => Ruling::No(Unfulfilled),
        Answer::Open => Ruling::NotYet(Pending::missing(Needed::unreadable())),
    }
}

/// Pattern: Adapter - a [`Condition`] seen as a decision about a [`ConditionAsk`].
///
/// A rule of the standard is `Send + Sync`, a [`Condition`] need not be: only one that is can be judged. A
/// `Box<dyn Condition>` (what a [`ConditionMaker`](super::ConditionMaker) builds, and so the parts of the condition
/// combinators) is not; `Box<dyn Condition + Send + Sync>` is judged as `Judged<dyn ..>` behind its own box.
#[derive(Clone, Copy, Debug)]
pub struct Judged<C: ?Sized>(pub C);

impl<'x, C: Condition + Send + Sync + ?Sized> DecideAsync<ConditionAsk<'x>> for Judged<C> {
    type Yes = Fulfilled;
    type No = Unfulfilled;

    fn decide_async<'a>(
        &'a self,
        given: &'a ConditionAsk<'x>,
    ) -> Deciding<'a, Fulfilled, Unfulfilled> {
        Box::pin(async move { ruling(self.0.fulfilled(given.bus(), given.at()).await) })
    }
}
