//! What a constraint looks at.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - a left operand of ODRL, its own vocabulary.

use std::fmt;

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::Term;

/// Pattern: Value Object - a left operand of an ODRL constraint (`odrl:dateTime`, `odrl:purpose`): the same form as a
/// [`Term`], but never an action: an operand cannot be passed where an action is asked.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Operand(Term);

impl CheckedName for Operand {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        Term::parse(text).map(Self)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
