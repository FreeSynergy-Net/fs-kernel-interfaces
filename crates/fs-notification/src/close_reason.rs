//! Why a notification is gone.
//!
//! Pattern: Value object (a closed set of freedesktop 9.2.1; the set is fixed by the standard).

/// Why a notification is gone (freedesktop 9.2.1).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CloseReason {
    /// The time ran out.
    Expired,
    /// The person closed it (or answered it).
    Dismissed,
    /// The program, or the end of its scope, closed it.
    Closed,
    /// Unknown (an outlet that cannot tell).
    Undefined,
}

impl CloseReason {
    /// The name (`expired`, `dismissed`, `closed`, `undefined`); also the AS2 extension field `fs:closeReason` later.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::Dismissed => "dismissed",
            Self::Closed => "closed",
            Self::Undefined => "undefined",
        }
    }
}
