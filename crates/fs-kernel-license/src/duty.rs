//! A duty that comes with a permission.
//!
//! Pattern: Value Object - the thing to do, named by a vocabulary word.

use crate::DutyKind;

/// Pattern: Value Object - one duty (`odrl:attribute`, `odrl:shareAlike`) a yes comes with.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Duty {
    kind: DutyKind,
}

impl Duty {
    /// The duty of `kind`.
    #[must_use]
    pub fn of(kind: DutyKind) -> Self {
        Self { kind }
    }

    /// What has to be done.
    #[must_use]
    pub fn kind(&self) -> &DutyKind {
        &self.kind
    }
}
