//! Where a bad name becomes a refusal.
//!
//! Pattern: Adapter - `fs_kernel_types::CheckedName::parse` answers with a `TypeProblem`; the edge of a module answers with a
//! [`Refusal`]. This is the one place that turns the one into the other, for every checked name. Deviation: it is an extension
//! trait over a foreign type, not a wrapping object.

use crate::module::kinds;
use fs_kernel_types::TypeProblem;

use super::CheckedName;
use crate::module::Refusal;

/// Pattern: Adapter - every [`CheckedName`] parsed at the edge of a module. Implemented for all of them, here only.
pub trait AtEdge: CheckedName {
    /// [`CheckedName::parse`], with the problem as a refusal.
    ///
    /// # Errors
    /// `bad-arguments` 400. The refusal names the problem and does not repeat `text`.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    fn at_edge(text: &str) -> Result<Self, Refusal> {
        Self::parse(text).map_err(refused)
    }
}

impl<N: CheckedName> AtEdge for N {}

/// The one refusal of a bad name.
fn refused(problem: TypeProblem) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, &format!("not a name: {problem}"))
}
