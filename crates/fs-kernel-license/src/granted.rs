//! A yes of a license.
//!
//! Pattern: Result Object - a yes always carries the duties that come with it.

use crate::{Basis, Duty};

/// Pattern: Result Object - what a yes of [`License::may`](crate::License::may) carries: what it stands on and the duties
/// that come with it. A "yes, distribute" without the attribution duty of CC-BY is a wrong yes.
#[derive(Clone, Debug, PartialEq)]
pub struct Granted {
    basis: Basis,
    duties: Vec<Duty>,
}

impl Granted {
    /// The yes on `basis`, with `duties` (sorted, each once).
    #[must_use]
    pub fn on(basis: Basis, mut duties: Vec<Duty>) -> Self {
        duties.sort();
        duties.dedup();
        Self { basis, duties }
    }

    /// What it stands on.
    #[must_use]
    pub fn basis(&self) -> &Basis {
        &self.basis
    }

    /// The duties that come with it.
    #[must_use]
    pub fn duties(&self) -> &[Duty] {
        &self.duties
    }
}
