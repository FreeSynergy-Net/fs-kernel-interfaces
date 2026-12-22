//! A kind of problem that is nothing but its word and its status.
//!
//! Pattern: Value Object that is a Strategy - data answers the questions of [`ProblemKind`], so a new kind is a new
//! constant and no existing file changes.

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_types::contract_name::CheckedName;

use crate::object::Keyed;

/// Pattern: Value Object - a kind of problem: its word (`forbidden`, a dotted lower-case word) and its [`Status`].
///
/// A `&'static NamedKind` is also a [`Why`]: the reason that says no more than its kind (its code is the word).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedKind {
    word: ReasonCode,
    status: Status,
}

impl NamedKind {
    /// The constant kind `word` with `status`, for `const` items: there a bad word or status does not compile.
    ///
    /// # Panics
    /// `word` is not a dotted lower-case word, or `status` is not in 400 to 599; in a `const` item that is a compile error.
    #[must_use]
    pub const fn fixed(word: &'static str, status: u16) -> Self {
        Self {
            word: ReasonCode::fixed(word),
            status: Status::fixed(status),
        }
    }

    /// Text and number that arrived at run time; `None` if either is not what a kind has.
    pub(super) fn read(word: &str, status: u16) -> Option<Self> {
        Some(Self {
            word: ReasonCode::parse(word).ok()?,
            status: Status::new(status).ok()?,
        })
    }
}

impl Keyed for NamedKind {
    fn key(&self) -> &str {
        self.word.as_str()
    }
}

impl ProblemKind for NamedKind {
    fn status(&self) -> Status {
        self.status
    }
}

impl Why for &'static NamedKind {
    fn kind(&self) -> &'static dyn ProblemKind {
        *self
    }

    fn code(&self) -> ReasonCode {
        self.word.clone()
    }
}
