//! The condition: a pure question about an object with the answer yes, no or null.
//!
//! Pattern: Specification - a condition is an object that says whether another object satisfies it.

/// Pattern: Specification - ONE name for a condition over an object: `Some(true)` it holds, `Some(false)` it does not
/// hold, `None` it is null (not known; the SQL standard's three values). Pure: the same object gives the same answer and
/// nothing is written.
///
/// The filter kind of the operator family is the FILTER KIND of this trait: [`Filter`](crate::Filter) judges its input
/// with the three values of [`Answer`](crate::Answer) and is an [`Operator`](crate::Operator) with a kind and a version.
/// The two are related by name only; there is no conversion between [`Answer`](crate::Answer) and a condition in either
/// direction. A check ([`Check`](crate::Check)) is a condition built into an object kind and sealed.
pub trait Condition<T: ?Sized> {
    /// Whether `object` satisfies the condition: `Some(true)`, `Some(false)`, or `None` when it is not known.
    fn holds(&self, object: &T) -> Option<bool>;
}
