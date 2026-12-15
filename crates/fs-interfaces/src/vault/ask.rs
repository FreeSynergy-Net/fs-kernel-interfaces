//! What the vault rules are asked.
//!
//! Pattern: Parameter Object - the action, the facts of the entry and the access kind. NO stamp: a `Stamped` is made by the door of the
//! HOST and is never on the wire, so the service cannot hold one (review R1); the host decorator answers everything that needs it.

use fs_kernel_decision::{Decide, NeedKey, Needed, Pending};

use super::{AccessKind, AccessName, EntryKind, Granted, VaultAction, VaultDenied};
use crate::vault_capnp::EntryState;

/// The need key of a consent: the one thing a lease waits for. It names no entry and no label (review D5b).
pub const VAULT_CONSENT: NeedKey = NeedKey::fixed("vault.consent");

/// What a not-yet of the vault waits for: the person's consent, and nothing else.
#[must_use]
pub fn consent_needed() -> Pending {
    Pending::missing(Needed::of(VAULT_CONSENT))
}

/// Pattern: Value Object - the facts of one entry the rules need: its kind, its state and the access names that were allowed.
/// No label and no id: the rules decide on facts, and a refusal never names the entry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EntryFacts {
    /// The kind of the entry.
    pub kind: EntryKind,
    /// Where the entry is in its steps.
    pub state: EntryState,
    /// The access names the person agreed to.
    pub allowed: Vec<AccessName>,
}

impl EntryFacts {
    /// The facts of an entry of `kind` in `state` that the person agreed `allowed` to.
    #[must_use]
    pub fn new(kind: EntryKind, state: EntryState, allowed: Vec<AccessName>) -> Self {
        Self {
            kind,
            state,
            allowed,
        }
    }
}

/// Pattern: Parameter Object - what is asked of the vault rules. `#[non_exhaustive]`: fields can be added later.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct VaultAsk<'a> {
    /// What is wanted.
    pub action: VaultAction,
    /// The entry it is about.
    pub entry: &'a EntryFacts,
    /// The access that asks, resolved at `introduce`.
    pub access: &'a AccessKind,
}

impl<'a> VaultAsk<'a> {
    /// The ask.
    #[must_use]
    pub fn new(action: VaultAction, entry: &'a EntryFacts, access: &'a AccessKind) -> Self {
        Self {
            action,
            entry,
            access,
        }
    }
}

/// Pattern: Specification on the decision standard - what one access kind may do with one entry. SERVICE side only (V5): pure,
/// keeps no state, fails closed (`Ruling::granted` is the only way to a yes). It does not change anything: lease use, consent
/// and audit are done by the access that asks it.
pub trait VaultRules: for<'a> Decide<VaultAsk<'a>, Yes = Granted, No = VaultDenied> {}

impl<R> VaultRules for R where R: for<'a> Decide<VaultAsk<'a>, Yes = Granted, No = VaultDenied> {}
