//! The code of a reason.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - checked once, then read as written.

use std::fmt;

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

use crate::name_form::dotted;

/// Pattern: Value Object - the stable code of a no (`no-rule`, `holder.confirm`): a dotted lower-case word of at most
/// [`DOTTED_NAME_MAX`](crate::DOTTED_NAME_MAX) bytes, never a sentence.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReasonCode(String);

impl CheckedName for ReasonCode {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        dotted(text)?;
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ReasonCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
