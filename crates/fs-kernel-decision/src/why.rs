//! What a no is.
//!
//! Pattern: Strategy - every reason answers for itself.

use std::fmt::Debug;

use crate::{ProblemKind, ReasonCode};

/// Pattern: Strategy - what a No IS: its problem kind and a code. It is turned into a refusal only at the edge.
pub trait Why: Debug + Send + Sync {
    /// The kind of problem this reason is.
    fn kind(&self) -> &'static dyn ProblemKind;

    /// The stable code of this reason, for the program to word.
    fn code(&self) -> ReasonCode;
}
