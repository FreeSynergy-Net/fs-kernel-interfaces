//! The typed face of the rules answer beside its text reason (module-kit KC-1).
//!
//! Pattern: Adapter - the reason as the one code object of the decision standard; `deny(&str)` stays.

use fs_kernel_decision::ReasonCode;
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use super::Verdict;

impl Verdict {
    /// [`Verdict::deny`] with the reason as the ONE code object of the decision standard (cut module-kit KC-1; a fixed
    /// code is `ReasonCode::fixed` in a `const`). No second code type exists.
    #[must_use]
    pub fn deny_code(code: &ReasonCode) -> Self {
        Self::deny(code.as_str())
    }

    /// The code of a no; `Ok(None)` = no reason to give (allowed).
    ///
    /// This is NOT the question "is it allowed": that stays [`Verdict::is_allowed`] alone.
    ///
    /// # Errors
    /// The reason of this no is no [`ReasonCode`] (a rule built it from free text). Still a no.
    pub fn reason_code(&self) -> Result<Option<ReasonCode>, TypeProblem> {
        match self {
            Self::Allow => Ok(None),
            Self::Deny { reason } => ReasonCode::parse(reason).map(Some),
        }
    }
}
