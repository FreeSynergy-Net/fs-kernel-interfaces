//! An export license that is accepted.
//!
//! Pattern: Result Object - a yes that names what it was checked against.

use crate::Basis;

/// Pattern: Result Object - the yes of [`License::accepts_export`](crate::License::accepts_export): the sources the
/// chosen license was checked against (it is never looser than any of them).
#[derive(Clone, Debug, PartialEq)]
pub struct Accepted {
    against: Vec<Basis>,
}

impl Accepted {
    /// Accepted against `against`.
    #[must_use]
    pub fn against(against: Vec<Basis>) -> Self {
        Self { against }
    }

    /// The sources checked.
    #[must_use]
    pub fn checked(&self) -> &[Basis] {
        &self.against
    }
}
