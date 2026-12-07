//! A condition as data, and the makers that build the objects from it.
//!
//! Pattern: Factory Method in a Registry - workflows and effects are descriptions, not programs: a [`ConditionSpec`] names a kind,
//! its arguments and its parts; the [`ConditionMaker`] of that kind builds the object. Deviation: none.

use crate::module::{Refusal, Value};

use super::{Condition, Keyed, Registry};

/// Pattern: Value Object - a condition as data (workflows and effects are descriptions, not programs): a kind, its arguments, its parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConditionSpec {
    /// The key of the maker (`all`, `any`, `one`, `not`, `tally.passed`, `work.complete` ...).
    pub kind: String,
    /// Arguments of a leaf, by name.
    pub args: Vec<Value>,
    /// The parts of a combinator.
    pub parts: Vec<ConditionSpec>,
}

/// Pattern: Factory Method in a Registry - builds the condition object of ONE kind from its description. A module adds its leaves by
/// registering makers; the combinators are makers like any other.
pub trait ConditionMaker: Keyed {
    /// The object for `spec`; `makers` builds the parts.
    ///
    /// # Errors
    /// `bad-arguments`: the description does not fit this kind; `unknown-kind`: a part names a kind nobody registered.
    #[allow(clippy::result_large_err)]
    fn make(
        &self,
        spec: &ConditionSpec,
        makers: &Registry<dyn ConditionMaker>,
    ) -> Result<Box<dyn Condition>, Refusal>;
}
