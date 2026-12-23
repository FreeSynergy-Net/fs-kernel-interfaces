//! Where things live.
//!
//! Pattern: Specification - the ONE places object of the family (risk R3 of the contract): the anchors, as DATA. A program is made
//! trusted only by the kernel functions [`trust_program`](crate::trust_program) and [`trust_system_tool`](crate::trust_system_tool),
//! which read the facts of the files themselves; a family cannot mint a [`TrustedProgram`](crate::TrustedProgram) by implementing this
//! trait (advisor row M3: a trait method that trusts an overridable `inspect` was a hole).

use crate::{PersonAnchors, PlaceRefusal, SessionPerson, SystemAnchors};

/// Pattern: Specification - the places of one family. System paths are security floors; the per-person ones come from the
/// OS's own API, never from an environment variable.
pub trait Places: Send + Sync {
    /// The system anchors (the family's list of where programs and tools may live; the kernel adds its own floor in code).
    fn system(&self) -> &SystemAnchors;

    /// The anchors of `person`.
    ///
    /// # Errors
    /// The OS cannot name them: never guessed.
    fn person(&self, person: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal>;
}
