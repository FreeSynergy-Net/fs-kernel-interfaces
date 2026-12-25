//! What an implementor of a check hands the kit.
//!
//! Pattern: Strategy - the implementor supplies its checks and one object behind one trait; the rows know no kind.

use crate::Check;

/// Pattern: Strategy - three checks over one object: one whose condition holds, one that says no, one that is null.
pub trait CheckFixture {
    /// What the checks are run on.
    type Object: 'static;

    /// A check whose condition holds for [`object`](Self::object).
    fn holding(&self) -> &Check<Self::Object>;

    /// A check whose condition says `Some(false)` for [`object`](Self::object).
    fn failing(&self) -> &Check<Self::Object>;

    /// A check whose condition is null (`None`) for [`object`](Self::object).
    fn null(&self) -> &Check<Self::Object>;

    /// The object the checks are run on.
    fn object(&self) -> &Self::Object;
}
