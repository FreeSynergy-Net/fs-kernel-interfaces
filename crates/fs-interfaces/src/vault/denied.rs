//! The no of the vault, and its yes.
//!
//! Pattern: Strategy (a `Why`) + Value Object - the refusal is a code from a closed set, never a label, kind, id or engine text.

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};

use crate::module::kinds;

/// Pattern: State (a closed set) - why the vault said no. Nothing else can ever be on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VaultReason {
    /// Not for this access (also: no such entry, a disabled one; hidden and absent are the same answer).
    NoAccess,
    /// The person has to agree first; nothing else is said.
    NotYet,
    /// The lease was used, or its life is over.
    LeaseUsed,
    /// A sealed value does not belong to its row.
    Mismatch,
    /// The input is not of the form asked.
    BadInput,
    /// The vault is locked.
    Locked,
}

impl VaultReason {
    /// Every reason.
    pub const ALL: [Self; 6] = [
        Self::NoAccess,
        Self::NotYet,
        Self::LeaseUsed,
        Self::Mismatch,
        Self::BadInput,
        Self::Locked,
    ];

    /// The stable code of the reason.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::NoAccess => "no-access",
            Self::NotYet => "not-yet",
            Self::LeaseUsed => "lease-used",
            Self::Mismatch => "mismatch",
            Self::BadInput => "bad-input",
            Self::Locked => "locked",
        }
    }
}

/// Pattern: Strategy (a [`Why`]) - the no of the vault: `forbidden` 403 with one of the codes of [`VaultReason`]. It holds no
/// label, no kind and no id, so it can be logged and sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VaultDenied {
    reason: VaultReason,
}

impl VaultDenied {
    /// A no for `reason`.
    #[must_use]
    pub fn because(reason: VaultReason) -> Self {
        Self { reason }
    }

    /// Not for this access.
    #[must_use]
    pub fn no_access() -> Self {
        Self::because(VaultReason::NoAccess)
    }

    /// The person has to agree first.
    #[must_use]
    pub fn not_yet() -> Self {
        Self::because(VaultReason::NotYet)
    }

    /// The reason.
    #[must_use]
    pub fn reason(&self) -> VaultReason {
        self.reason
    }
}

impl Why for VaultDenied {
    fn kind(&self) -> &'static dyn ProblemKind {
        kinds::FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(match self.reason {
            VaultReason::NoAccess => "no-access",
            VaultReason::NotYet => "not-yet",
            VaultReason::LeaseUsed => "lease-used",
            VaultReason::Mismatch => "mismatch",
            VaultReason::BadInput => "bad-input",
            VaultReason::Locked => "locked",
        })
    }
}

/// Pattern: Value Object - the yes of the vault rules. It carries NOTHING: no value, no label, no id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Granted;

impl Granted {
    /// The yes. Only a rule says it; it opens nothing by itself (only `Ruling::granted` turns it into an act).
    #[must_use]
    pub fn by_rules() -> Self {
        Self
    }
}
