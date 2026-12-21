//! What a vault call does.
//!
//! Pattern: State (a closed set) - the fifteen things the vault access can do; the set is the trait `VaultAccess`, so a new action is a new method.

use super::word::VaultWord;

/// Pattern: State (a closed set) - one method of the vault access, as the rules see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VaultAction {
    /// Use a value once, in a handshake.
    Lease,
    /// Show a value once to the person.
    ShowOnce,
    /// Take a typed value from a secret field.
    Input,
    /// Let the vault make a value itself.
    Generate,
    /// Ask for a new value of an entry.
    Rotate,
    /// Make the new value the entry's value.
    Confirm,
    /// Give up a rotation.
    CancelRotate,
    /// Switch an entry off.
    Disable,
    /// Switch an entry on.
    Enable,
    /// Forget an entry.
    Forget,
    /// Read the metadata of one entry.
    Meta,
    /// List the entries.
    List,
    /// Write the consent of an access kind for an entry.
    Allow,
    /// Change how the vault itself is opened (today: a new password under the passphrase way; an act on the vault, not on an entry).
    ChangeWay,
    /// The receiving module's door takes a typed secret that a dialog of the person made for it (pending -> usable, once).
    ClaimInput,
}

impl VaultAction {
    /// Every action, in the order of the methods of the trait.
    pub const ALL: [Self; 15] = [
        Self::Lease,
        Self::ShowOnce,
        Self::Input,
        Self::Generate,
        Self::Rotate,
        Self::Confirm,
        Self::CancelRotate,
        Self::Disable,
        Self::Enable,
        Self::Forget,
        Self::Meta,
        Self::List,
        Self::Allow,
        Self::ChangeWay,
        Self::ClaimInput,
    ];

    /// Whether this is an act on the entries themselves that only a person may do (management and consent): everything but
    /// `Lease`. (`ShowOnce` and `Input` are the person's field work; they are person-only too.)
    #[must_use]
    pub fn is_person_work(self) -> bool {
        self != Self::Lease
    }

    /// The wire word of this action (`show-once`): the same word the refused list uses where an action is one of them.
    #[must_use]
    pub const fn word(self) -> VaultWord {
        VaultWord::wire(match self {
            Self::Lease => "lease",
            Self::ShowOnce => "show-once",
            Self::Input => "input",
            Self::Generate => "generate",
            Self::Rotate => "rotate",
            Self::Confirm => "confirm",
            Self::CancelRotate => "cancel-rotate",
            Self::Disable => "disable",
            Self::Enable => "enable",
            Self::Forget => "forget",
            Self::Meta => "meta",
            Self::List => "list",
            Self::Allow => "allow",
            Self::ChangeWay => "change-way",
            Self::ClaimInput => "claim-input",
        })
    }
}
