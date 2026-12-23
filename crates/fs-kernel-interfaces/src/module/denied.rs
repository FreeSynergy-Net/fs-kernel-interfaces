//! The no of the rights rules.
//!
//! Pattern: Strategy - the reason answers for itself ([`Why`]); it is turned into a [`Refusal`](super::Refusal) only at the edge.

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};
use fs_kernel_types::{CheckedName as _, TypeProblem};

use super::kinds;

/// Pattern: Strategy (a [`Why`]) - the no of a [`RightsRules`](super::RightsRules): `forbidden` 403 with a code as the reason,
/// never a foreign sentence.
///
/// Built from a code object ([`Denied::because`], [`Denied::fixed`] for a `const`), or from text that arrived at run time
/// ([`Denied::parse`], checked once).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied {
    code: ReasonCode,
}

impl Denied {
    /// A no for `code`.
    #[must_use]
    pub fn because(code: ReasonCode) -> Self {
        Self { code }
    }

    /// A no for the constant `code`, for `const` items: there a bad code does not compile.
    ///
    /// # Panics
    /// `code` is not a dotted lower-case word; in a `const` item that is a compile error.
    #[must_use]
    pub const fn fixed(code: &'static str) -> Self {
        Self {
            code: ReasonCode::fixed(code),
        }
    }

    /// A no for a code that arrived as text.
    ///
    /// # Errors
    /// `code` is not a [`ReasonCode`].
    pub fn parse(code: &str) -> Result<Self, TypeProblem> {
        ReasonCode::parse(code).map(Self::because)
    }
}

impl Why for Denied {
    fn kind(&self) -> &'static dyn ProblemKind {
        kinds::FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        self.code.clone()
    }
}
