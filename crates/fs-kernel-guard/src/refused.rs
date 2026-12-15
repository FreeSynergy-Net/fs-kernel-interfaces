//! The no of the gate.
//!
//! Pattern: Strategy - a refusal answers for itself (`Why`): its problem kind and its code. A new reason is a new constant,
//! no `match` over all of them outside this file.

use std::fmt;

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;

/// The kind of problem of a call the guard does not release (403).
struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// The kind of problem of a guard that is stopped (503).
struct Unavailable;

impl Keyed for Unavailable {
    fn key(&self) -> &'static str {
        "unavailable"
    }
}

impl ProblemKind for Unavailable {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(503);
        STATUS
    }
}

/// Pattern: Strategy - one reason a call is refused: a stable code and its kind of problem. The code list grows by new
/// constants (the skeleton has the three of the brake itself; the rest of the legacy list follows with the module).
#[derive(Clone, Copy)]
pub struct GuardReason {
    code: &'static str,
    kind: &'static dyn ProblemKind,
}

impl GuardReason {
    /// The guard is stopped: nothing is allowed, nothing is asked. 503.
    pub const STOPPED: Self = Self {
        code: "guard.stopped",
        kind: &Unavailable,
    };
    /// Nothing is released for this participant in this program, so there is nothing to ask about. 403.
    pub const NOT_RELEASED: Self = Self {
        code: "guard.not-released",
        kind: &Forbidden,
    };
    /// The class is never a tool (secret, admin, engine only): not released, not asked. 403.
    pub const EXCLUDED: Self = Self {
        code: "guard.excluded",
        kind: &Forbidden,
    };

    /// The code as a word.
    #[must_use]
    pub fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.code)
    }
}

impl fmt::Debug for GuardReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GuardReason({})", self.code)
    }
}

impl PartialEq for GuardReason {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code
    }
}

impl Eq for GuardReason {}

/// Pattern: Result Object - the no of the gate: ONE `Why` holding a [`GuardReason`]. No second verdict word (the module has
/// `Verdict` already).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    reason: GuardReason,
}

impl Refused {
    /// A refusal for `reason`.
    #[must_use]
    pub fn of(reason: GuardReason) -> Self {
        Self { reason }
    }

    /// Why.
    #[must_use]
    pub fn reason(&self) -> GuardReason {
        self.reason
    }
}

impl Why for Refused {
    fn kind(&self) -> &'static dyn ProblemKind {
        self.reason.kind
    }

    fn code(&self) -> ReasonCode {
        self.reason.code()
    }
}
