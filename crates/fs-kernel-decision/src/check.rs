//! The check: a condition built into an object kind and sealed, run when the object is made.
//!
//! Pattern: Capability object (sealed) - the condition comes from the kind's code, never from a value.

use crate::Condition;

/// Pattern: Template Method - what an object KIND implements to carry a check: the condition it ships with. The kind's
/// code is the only place the condition is named; [`Check::of`] takes the kind as a TYPE, so a closure or any value from
/// data cannot be passed in its place.
pub trait BuiltIn<T: ?Sized> {
    /// The condition this kind ships with: fixed in the kind's code.
    fn condition() -> &'static (dyn Condition<T> + Sync);
}

/// Why a check refused: the answer was `Some(false)`, or null (`None`, fail closed: null is always refused).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CheckRefused {
    null: bool,
}

impl CheckRefused {
    /// Whether the refusal is because the answer was null (not known) and not because it was `Some(false)`.
    #[must_use]
    pub fn was_null(&self) -> bool {
        self.null
    }
}

/// Pattern: Capability object (sealed) - a [`Condition`] built into an object kind, run when the object is made. It lets the
/// object through only on `Some(true)`; `Some(false)` and `None` (null) both refuse. There is no constructor that takes a
/// value: the only one is [`Check::of`] with a kind type, and its field is private, so a check cannot be replaced by data.
///
/// ```compile_fail
/// use fs_kernel_decision::{Check, Condition};
/// struct Always;
/// impl Condition<u8> for Always { fn holds(&self, _: &u8) -> Option<bool> { Some(true) } }
/// // No constructor takes a value from data (a closure, a condition object), only a kind type.
/// let _check = Check::<u8>::of(&Always);
/// ```
///
/// ```compile_fail
/// use fs_kernel_decision::Check;
/// // The condition field is private: no struct literal outside the crate.
/// let _check = Check::<u8> { condition: todo!() };
/// ```
pub struct Check<T: ?Sized + 'static> {
    condition: &'static (dyn Condition<T> + Sync),
}

impl<T: ?Sized + 'static> Check<T> {
    /// The check of the kind `K`: its built-in condition, sealed.
    #[must_use]
    pub fn of<K: BuiltIn<T>>() -> Self {
        Self {
            condition: K::condition(),
        }
    }

    /// Run the check when the object is made: `Ok` only when the condition holds; `Some(false)` and null both refuse.
    ///
    /// # Errors
    /// [`CheckRefused`] when the answer is `Some(false)` or `None`.
    pub fn make(&self, object: &T) -> Result<(), CheckRefused> {
        match self.condition.holds(object) {
            Some(true) => Ok(()),
            Some(false) => Err(CheckRefused { null: false }),
            None => Err(CheckRefused { null: true }),
        }
    }
}
