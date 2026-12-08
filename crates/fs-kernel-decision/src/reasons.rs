//! Every reason of an OR that said no.
//!
//! Pattern: Composite - several reasons answer as one reason.

use crate::{ProblemKind, ReasonCode, Why};

/// Pattern: Composite - the reasons of all parts that said no, in the order asked; never empty.
///
/// As a [`Why`] it answers with the kind and code of the first one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reasons<N> {
    first: N,
    rest: Vec<N>,
}

impl<N> Reasons<N> {
    pub(crate) fn one(reason: N) -> Self {
        Self {
            first: reason,
            rest: Vec::new(),
        }
    }

    pub(crate) fn join(mut self, more: Self) -> Self {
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
