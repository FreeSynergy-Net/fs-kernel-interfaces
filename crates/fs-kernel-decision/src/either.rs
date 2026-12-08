//! The reason of one of two rules.
//!
//! Pattern: Strategy by delegation - the reason that is there answers.

use crate::{ProblemKind, ReasonCode, Why};

/// Pattern: Strategy by delegation - the reason of the first or of the second rule of a [`Both`](crate::Both) or a
/// [`Then`](crate::Then). A closed set: there are two rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Either<A, B> {
    /// The first rule said no.
    First(A),
    /// The second rule said no.
    Second(B),
}

/// The reason of a [`Then`](crate::Then): the stage that said no.
pub type Stage<A, B> = Either<A, B>;

impl<A: Why, B: Why> Either<A, B> {
    fn reason(&self) -> &dyn Why {
        match self {
            Self::First(reason) => reason,
            Self::Second(reason) => reason,
        }
    }
}

impl<A: Why, B: Why> Why for Either<A, B> {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.reason().kind()
    }

    fn code(&self) -> ReasonCode {
        self.reason().code()
    }
}
