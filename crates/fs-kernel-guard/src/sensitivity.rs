//! Whether the object a read names is marked sensitive.
//!
//! Pattern: Value Object over a closed set (`Marked`, `Unmarked`, `Unknown`); the one rule about it stands in this file.

/// Pattern: Value Object - what is known of the object a call touches. `Unknown` counts as marked (fail shut): a read of
/// it asks every time, like a read of a marked object.
///
/// It is a fact of the call, not a risk class (the class doc of `Read` says sensitivity is decided at the object).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Sensitivity {
    /// The object is marked sensitive.
    Marked,
    /// The object was looked at and is not marked.
    Unmarked,
    /// Nobody could say.
    #[default]
    Unknown,
}

impl Sensitivity {
    /// True when a read of this object asks every time: marked, or not known.
    #[must_use]
    pub fn asks_every_time(self) -> bool {
        match self {
            Self::Marked | Self::Unknown => true,
            Self::Unmarked => false,
        }
    }
}
