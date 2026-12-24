//! The compiled floor every step has.
//!
//! Pattern: Strategy handed in at construction - the step type cannot be built without one.

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use super::{FactsFailure, OperatorRef, Target};
use crate::ParticipantName;

/// Pattern: Strategy - the compiled actors guard (G6): always applies, can only say yes, no or open, and is AND-ed with every
/// guard that data built. A guard of data can only ADD to it; data can never replace or skip it. It is handed to
/// [`Evaluator::new`](super::Evaluator::new), so building a step without it is impossible by type.
pub trait ActorsFloor: Send + Sync {
    /// Which operator this floor is (named in its refusals).
    fn operator(&self) -> &OperatorRef;

    /// The floor's answer for `actor` acting on `target`, read at `rev`; only `Yes` passes.
    ///
    /// # Errors
    /// [`FactsFailure`]: the door refuses.
    fn judge(
        &self,
        rev: Revision,
        target: &Target,
        actor: &ParticipantName,
    ) -> Result<Answer, FactsFailure>;
}
