//! The no of the door: who, and a code from a closed set.
//!
//! Pattern: Strategy - a refusal answers for itself (`Why`). The type is NEW in module `door`; the old `Refused` of the crate
//! root (AI release) moves out later, then this one is flattened to the root (card).

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;

use super::OperatorRef;

/// The kind of problem of a call the guard does not pass (403).
struct Denied;

impl Keyed for Denied {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Denied {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// The kind of problem of a guard that cannot be read (503): refused all the same, and told apart so the caller may ask again.
struct Down;

impl Keyed for Down {
    fn key(&self) -> &'static str {
        "unavailable"
    }
}

impl ProblemKind for Down {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(503);
        STATUS
    }
}

/// Pattern: Value Object over a closed set - why the door refuses. Every failure of the registry, every unknown kind, panic
/// and timeout is one of these (fail closed).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// A guard said no.
    Refused,
    /// A guard could not decide (`Open`): at the top that is a refusal, never a pass by waiting.
    Open,
    /// The registry could not be read.
    RegistryUnreadable,
    /// The registry did not answer in time.
    RegistryTimedOut,
    /// The registry is not ready (its module is down or not started): "guard registry not ready".
    RegistryNotReady,
    /// A bound guard is of a kind this build does not know.
    UnknownKind,
    /// A guard or the floor panicked, or its facts could not be read.
    GuardFailed,
    /// A stored guard failed the check at load (a NOT, a bad tree): refused as a whole.
    GuardMalformed,
    /// The compiled actors floor said no.
    FloorRefused,
    /// The store's revision, count or digest of bound guards is not the mark's: rollback, silent delete, swap or an unwritten change.
    Vanished,
    /// The mark could not be read from its source (the host's owner-only file): no mark, no pass.
    MarkUnreadable,
    /// The registry revision moved while the step ran: one snapshot per step, so it refuses.
    Moved,
    /// A pass was used for another target.
    WrongTarget,
    /// A pass was used by another actor.
    WrongActor,
    /// A pass was used after the registry revision moved on.
    Stale,
}

impl RefusalCode {
    /// Every code, once.
    pub const ALL: [Self; 15] = [
        Self::Refused,
        Self::Open,
        Self::RegistryUnreadable,
        Self::RegistryTimedOut,
        Self::RegistryNotReady,
        Self::UnknownKind,
        Self::GuardFailed,
        Self::GuardMalformed,
        Self::FloorRefused,
        Self::Vanished,
        Self::MarkUnreadable,
        Self::Moved,
        Self::WrongTarget,
        Self::WrongActor,
        Self::Stale,
    ];

    /// The stable code as a word.
    #[must_use]
    pub fn code(self) -> ReasonCode {
        ReasonCode::fixed(match self {
            Self::Refused => "door.refused",
            Self::Open => "door.open",
            Self::RegistryUnreadable => "door.registry-unreadable",
            Self::RegistryTimedOut => "door.registry-timed-out",
            Self::RegistryNotReady => "door.registry-not-ready",
            Self::UnknownKind => "door.unknown-kind",
            Self::GuardFailed => "door.guard-failed",
            Self::GuardMalformed => "door.guard-malformed",
            Self::FloorRefused => "door.floor-refused",
            Self::Vanished => "door.vanished",
            Self::MarkUnreadable => "door.mark-unreadable",
            Self::Moved => "door.moved",
            Self::WrongTarget => "door.wrong-target",
            Self::WrongActor => "door.wrong-actor",
            Self::Stale => "door.stale",
        })
    }

    /// Whether the cause is the registry being away (503) and not a decision (403).
    #[must_use]
    pub fn is_unavailable(self) -> bool {
        matches!(
            self,
            Self::RegistryUnreadable
                | Self::RegistryTimedOut
                | Self::RegistryNotReady
                | Self::MarkUnreadable
        )
    }
}

/// Which part of the mark differed from the store (the detail of a `Vanished` refusal, for the person).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differed {
    /// The revision differs (a rollback, or a revision the command did not write).
    Revision,
    /// The count of bound guards differs (a silent delete).
    Count,
    /// The digest of the guard set differs (a swap).
    Digest,
}

/// Pattern: Result Object - the no of the door: WHICH operator said it (`by`), a [`RefusalCode`] and, for a mark mismatch, which part differed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    by: OperatorRef,
    code: RefusalCode,
    differed: Option<Differed>,
}

impl Refused {
    /// A refusal by `by` with `code`.
    #[must_use]
    pub fn new(by: OperatorRef, code: RefusalCode) -> Self {
        Self {
            by,
            code,
            differed: None,
        }
    }

    /// A `Vanished` refusal by `by` that says which part of the mark differed.
    #[must_use]
    pub fn vanished(by: OperatorRef, part: Differed) -> Self {
        Self {
            by,
            code: RefusalCode::Vanished,
            differed: Some(part),
        }
    }

    /// For a mark mismatch: which part differed; `None` for every other refusal.
    #[must_use]
    pub fn differed(&self) -> Option<Differed> {
        self.differed
    }

    /// The operator that refused.
    #[must_use]
    pub fn by(&self) -> &OperatorRef {
        &self.by
    }

    /// The code.
    #[must_use]
    pub fn refusal_code(&self) -> RefusalCode {
        self.code
    }
}

impl Why for Refused {
    fn kind(&self) -> &'static dyn ProblemKind {
        if self.code.is_unavailable() {
            &Down
        } else {
            &Denied
        }
    }

    fn code(&self) -> ReasonCode {
        self.code.code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_a_distinct_dotted_word() {
        let mut words: Vec<String> = RefusalCode::ALL
            .iter()
            .map(|c| c.code().to_string())
            .collect();
        words.sort();
        words.dedup();
        assert_eq!(words.len(), RefusalCode::ALL.len());
    }

    #[test]
    fn a_refusal_names_who_and_why() {
        let refused = Refused::new(OperatorRef::door(), RefusalCode::RegistryNotReady);
        assert_eq!(refused.by(), &OperatorRef::door());
        assert_eq!(Why::kind(&refused).status().code(), 503);
        assert_eq!(Why::code(&refused).to_string(), "door.registry-not-ready");
        let no = Refused::new(OperatorRef::door(), RefusalCode::Refused);
        assert_eq!(Why::kind(&no).status().code(), 403);
    }
}
