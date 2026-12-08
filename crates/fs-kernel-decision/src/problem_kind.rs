//! One kind of problem.
//!
//! Pattern: Strategy in a Registry - a new kind is a new object, no existing file changes.

use fs_kernel_registry::Keyed;

use crate::Status;

/// Pattern: Strategy in a Registry - one kind of problem (`forbidden`, `conflict`, `not-yet` ...) with its status.
///
/// Its [`Keyed::key`] is the word of the kind; the registry is `Registry<dyn ProblemKind>`.
pub trait ProblemKind: Keyed + Send + Sync {
    /// The status a refusal of this kind carries.
    fn status(&self) -> Status;
}
