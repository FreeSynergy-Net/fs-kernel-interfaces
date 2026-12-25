//! The facts about the acting participant.
//!
//! Pattern: Adapter - the door reads facts through this trait, at ONE registry revision.

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use super::{ActorId, PositiveRef};

/// Why a fact could not be read.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactsFailure {
    /// The facts cannot be read.
    Unreadable,
    /// The facts did not come in time.
    TimedOut,
}

/// Pattern: Adapter - what is known about ONE participant, read at the registry revision `rev` the step took (never "now": a
/// revoke after that revision is seen by the next step). A fact that is not known answers `Open`, never `Yes`.
pub trait ActorFacts: Send + Sync {
    /// The participant these facts are about; the pass is bound to it.
    fn actor(&self) -> &ActorId;

    /// Whether `base` holds for the actor at `rev`. [`PositiveRef::Listed`] is decided by the door itself and never asked here.
    /// [`PositiveRef::InPerson`] is filled by the door from the connection it holds (`Context::in_person`): `No` under any run
    /// mark, for an AI on the person's seat, for a bot connection, for a module-started or unknown initiator, and for the connection
    /// of another person; a fact that cannot be told answers `Open`, never `Yes`.
    ///
    /// # Errors
    /// [`FactsFailure`] when the fact cannot be read; the door refuses.
    fn holds(&self, rev: Revision, base: &PositiveRef) -> Result<Answer, FactsFailure>;
}
