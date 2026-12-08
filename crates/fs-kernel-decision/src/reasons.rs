//! Every reason of several parts that said no.
//!
//! Pattern: Composite - several reasons answer as one reason.

use crate::{ProblemKind, ReasonCode, Why};

/// Pattern: Composite - the reasons of all parts that said no, in the order asked; never empty.
///
/// Built by [`Reasons::one`] and [`Reasons::join`]; an OR ([`Any`](crate::Any)) and the collecting AND
/// ([`Ruling::and_keeping`](crate::Ruling::and_keeping)) put them together.
///
/// As a [`Why`] it answers with the kind and code of the first one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reasons<N> {
    first: N,
    rest: Vec<N>,
}

impl<N> Reasons<N> {
    /// A list of exactly this one reason.
    #[must_use]
    pub fn one(reason: N) -> Self {
        Self {
            first: reason,
            rest: Vec::new(),
        }
    }

    /// These reasons, then all of `more`, both in their own order; nothing is dropped or merged.
    #[must_use]
    pub fn join(mut self, more: Self) -> Self {
        self.rest.push(more.first);
        self.rest.extend(more.rest);
        self
    }

    /// Every reason, the first one first.
    pub fn iter(&self) -> impl Iterator<Item = &N> {
        std::iter::once(&self.first).chain(&self.rest)
    }
}

impl<N: Why> Why for Reasons<N> {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.first.kind()
    }

    fn code(&self) -> ReasonCode {
        self.first.code()
    }
}
