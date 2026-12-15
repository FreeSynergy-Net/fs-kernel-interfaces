//! Whether a family is the machine.
//!
//! Pattern: Value Object - an answer with two values, not a `bool` the caller must interpret (section 7a.7).

/// Pattern: Value Object - whether a family fits a host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// The family is the machine (or one of the kinds of it).
    Yes,
    /// It is not.
    No,
}

impl Fit {
    /// Whether it fits.
    #[must_use]
    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }
}
