//! A part of a family: here, or declared away.
//!
//! Pattern: Value Object + Null Object - a part is either here or away with its reason, never a silent no-op. Asking the
//! parents in their declared order, and only UP, is [`first_here`].

use std::fmt;
use std::sync::Arc;

use fs_kernel_interfaces::Unsupported;

use crate::OsFamily;

/// Pattern: Value Object - one part of a family: [`Offered::Here`] (the object that serves it) or [`Offered::Away`] (declared
/// not possible, with the reason of ADR 0045).
pub enum Offered<'a, T: ?Sized> {
    /// The part is here.
    Here(&'a T),
    /// The part is declared away: fail closed.
    Away(Unsupported),
}

impl<'a, T: ?Sized> Offered<'a, T> {
    /// The part, when it is here.
    #[must_use]
    pub fn here(&self) -> Option<&'a T> {
        match self {
            Self::Here(part) => Some(part),
            Self::Away(_) => None,
        }
    }

    /// Whether it is away.
    #[must_use]
    pub fn is_away(&self) -> bool {
        matches!(self, Self::Away(_))
    }

    /// Why it is away.
    #[must_use]
    pub fn away(&self) -> Option<&Unsupported> {
        match self {
            Self::Here(_) => None,
            Self::Away(why) => Some(why),
        }
    }

    /// Where the part lives, for comparing two answers (the kit asks which family answers); `None` when away.
    #[must_use]
    #[cfg(feature = "kit")]
    pub fn address(&self) -> Option<usize> {
        self.here()
            .map(|part| std::ptr::from_ref(part).cast::<()>() as usize)
    }
}

impl<T: ?Sized> fmt::Debug for Offered<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Here(_) => f.write_str("Here"),
            Self::Away(why) => write!(f, "Away({why})"),
        }
    }
}

/// Asks `parents` in their declared order; the first that has the part answers. None has it: away, with the part named.
/// Delegation goes only UP, never sideways.
pub(crate) fn first_here<'a, T: ?Sized>(
    part: &'static str,
    parents: &'a [Arc<dyn OsFamily>],
    ask: impl Fn(&'a dyn OsFamily) -> Offered<'a, T>,
) -> Offered<'a, T> {
    for parent in parents {
        if let here @ Offered::Here(_) = ask(parent.as_ref()) {
            return here;
        }
    }
    Offered::Away(Unsupported::new(
        part,
        "no family on the way up offers this part (fail closed)",
    ))
}
