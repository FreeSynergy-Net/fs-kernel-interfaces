//! One constraint of a rule.
//!
//! Pattern: Specification - one constraint (a left operand) answers from the use context.

use std::any::Any;
use std::fmt::Debug;

use fs_kernel_decision::{NeedKey, Needed, Pending, Ruling};

use crate::{Operand, Unmet, UseContext};

/// Pattern: Specification - one ODRL constraint: it looks at ONE left operand ([`Operand`]) of the use and answers yes
/// or no; a fact it needs and the context lacks is a not-yet, never a yes. A new kind (an audience, a place) is a new
/// object of this trait; no existing file changes.
pub trait Constraint: Any + Debug + Send + Sync {
    /// What this constraint looks at.
    fn operand(&self) -> &Operand;

    /// Whether the constraint holds around `around`.
    fn holds(&self, around: &UseContext) -> Ruling<(), Unmet>;

    /// Whether this constraint lets no more through than `other`. Constraints on different operands, or of kinds that
    /// cannot be compared, are a not-yet that names what is missing ([`incomparable`]), never a yes.
    fn within(&self, other: &dyn Constraint) -> Ruling<(), Unmet>;

    /// A copy of this constraint (a rule is cloned with its constraints).
    fn boxed(&self) -> Box<dyn Constraint>;

    /// This constraint as `Any`, so a kind can read another of its own kind in [`within`](Self::within).
    fn as_any(&self) -> &dyn Any;
}

impl Clone for Box<dyn Constraint> {
    fn clone(&self) -> Self {
        self.boxed()
    }
}

/// The not-yet of two constraints that cannot be compared.
pub fn incomparable<Y>() -> Ruling<Y, Unmet> {
    Ruling::NotYet(Pending::missing(Needed::of(NeedKey::fixed(
        "constraint.comparable",
    ))))
}

/// The not-yet of a fact the context does not know (`word` such as `use.at`).
pub fn unknown_fact<Y>(word: &'static str) -> Ruling<Y, Unmet> {
    Ruling::NotYet(Pending::missing(Needed::of(NeedKey::fixed(word))))
}
