//! What ONE introduced connection may ask of the vault.
//!
//! Pattern: Proxy (Capability) - made by the composition root only (`Vault.introduce`), never asked for by a module. It does the
//! work and asks the service-side `VaultRules` first; it is NOT a decision (review VA-M1).

use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_types::contract_name::CommandKey;
use fs_kernel_types::{Secret, SecretId};

use super::{
    AccessKind, AccessName, EntryKind, EntryLabel, Lease, Purpose, SecretField, VaultDenied,
};
use crate::object::Stamped;
use crate::vault_capnp::EntryState;

/// Pattern: Value Object - who a typed secret is FOR: the door of the receiving module and the command it is given to. Both come from
/// the declaration of the form, never from what the person typed; the vault binds the pending entry to them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InputTarget {
    /// The door (access name) of the module that receives the id.
    pub door: AccessName,
    /// The command of that module the id is given to.
    pub command: CommandKey,
}

impl InputTarget {
    /// The secret is for `command` of the module behind `door`.
    #[must_use]
    pub fn new(door: AccessName, command: CommandKey) -> Self {
        Self { door, command }
    }
}

/// Pattern: Parameter Object - what a person types in to make an entry: its kind and label. No consent: that is `allow`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NewEntry {
    /// The kind of the entry.
    pub kind: EntryKind,
    /// What the person calls it.
    pub label: EntryLabel,
    /// Who it is for, when a dialog makes it for a module: then the entry is PENDING until that module's door claims it.
    pub target: Option<InputTarget>,
}

impl NewEntry {
    /// A new entry of `kind` called `label`, for nobody in particular.
    #[must_use]
    pub fn new(kind: EntryKind, label: EntryLabel) -> Self {
        Self {
            kind,
            label,
            target: None,
        }
    }

    /// For the module behind `target`: pending until its door claims it, wiped when never claimed.
    #[must_use]
    pub fn bound_to(mut self, target: InputTarget) -> Self {
        self.target = Some(target);
        self
    }
}

/// Pattern: Value Object - the metadata of an entry, never the value. For the person's own surface only.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EntryMeta {
    /// The reference.
    pub id: SecretId,
    /// The kind.
    pub kind: EntryKind,
    /// What the person calls it.
    pub label: EntryLabel,
    /// Where it is in its steps.
    pub state: EntryState,
    /// The access names the person agreed to.
    pub allowed: Vec<AccessName>,
    /// `show_once` was used.
    pub shown: bool,
}

impl EntryMeta {
    /// The metadata of one entry.
    #[must_use]
    pub fn new(
        id: SecretId,
        kind: EntryKind,
        label: EntryLabel,
        state: EntryState,
        allowed: Vec<AccessName>,
        shown: bool,
    ) -> Self {
        Self {
            id,
            kind,
            label,
            state,
            allowed,
            shown,
        }
    }
}

/// Pattern: Proxy (Capability) - the fifteen things one introduced access may ask. Every method takes the door-made `&Stamped`
/// of the command being served (never a name) and answers a refusal from the closed set of [`VaultDenied`]. Async and local
/// (`?Send`), as `Start` is `Rc`.
///
/// Management (`generate` ... `allow`) is granted only to a person field of the management package, for a person themselves.
#[async_trait(?Send)]
pub trait VaultAccess {
    /// Use a value once, in a handshake.
    async fn lease(
        &self,
        id: &SecretId,
        purpose: &Purpose,
        stamped: &Stamped,
    ) -> Result<Lease, VaultDenied>;
    /// Show a value once to the person.
    async fn show_once(
        &self,
        id: &SecretId,
        stamped: &Stamped,
    ) -> Result<Secret<Vec<u8>>, VaultDenied>;
    /// The capability of a secret field for a new entry.
    async fn input(&self, entry: &NewEntry, stamped: &Stamped) -> Result<SecretField, VaultDenied>;
    /// Let the vault make a value of `bytes` random bytes itself.
    async fn generate(
        &self,
        entry: &NewEntry,
        bytes: u16,
        stamped: &Stamped,
    ) -> Result<SecretId, VaultDenied>;
    /// Ask for a new value of an entry.
    async fn rotate(&self, id: &SecretId, stamped: &Stamped) -> Result<SecretField, VaultDenied>;
    /// Make the new value the entry's value.
    async fn confirm(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied>;
    /// Give up a rotation.
    async fn cancel_rotate(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied>;
    /// Switch an entry off.
    async fn disable(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied>;
    /// Switch an entry on.
    async fn enable(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied>;
    /// Forget an entry.
    async fn forget(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied>;
    /// The metadata of one entry.
    async fn meta(&self, id: &SecretId, stamped: &Stamped) -> Result<EntryMeta, VaultDenied>;
    /// The metadata of the vault's own person's entries.
    async fn list(&self, stamped: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied>;
    /// The consent write (review VA-M4): the person agrees that `access` may use the entry. Exists only on a management field.
    async fn allow(
        &self,
        id: &SecretId,
        access: &AccessName,
        stamped: &Stamped,
    ) -> Result<(), VaultDenied>;
    /// Change how the vault itself is opened (today: a new password under the passphrase way; an act on the vault, never on an entry; the new password is asked by the service
    /// itself and never goes over this call). Exists only on a management field; the default is the answer of a door that does not
    /// have the power, so an implementor that does not offer it needs no code and a new method never breaks one.
    ///
    /// # Errors
    /// [`VaultDenied`]: `no-access` unless the implementor offers it.
    async fn change_way(&self, _stamped: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }
    /// The receiving module's door takes a secret a dialog of the person typed for it (additive; the default is the answer of a door that
    /// does not have the power). ONE use: it succeeds only when the claiming door is the target the entry was bound to, the owner is the
    /// stamped person, the command was started by that person themselves, the entry is still pending and was never claimed. Everything
    /// else answers like an unknown id (no way to tell). A claimed entry is usable only by that door.
    ///
    /// # Errors
    /// [`VaultDenied`]: `no-access` unless the implementor offers it.
    async fn claim_input(&self, _id: &SecretId, _stamped: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }
}

/// Pattern: Proxy (the root of one connection) - the ONLY things a connection can do without an access: `introduce`, once, and `lock`.
/// Every other method of the old root answers `no-access` on the wire and has no Rust form.
#[async_trait(?Send)]
pub trait VaultRoot {
    /// The one access of this connection, for the already parsed `access` (see `AccessKinds::parse_spec`). The vault resolves the
    /// facts itself (its catalog: does the package or part exist, which entry kinds the module runs with).
    ///
    /// # Errors
    /// `no-access`: unknown package or part, an undeclared kind, or a second `introduce` on this connection. `locked`.
    async fn introduce(&self, access: AccessKind) -> Result<Rc<dyn VaultAccess>, VaultDenied>;

    /// The quick lock: the key leaves the memory and every access held answers `locked`. Locking fails closed, so it stays on the root.
    fn lock(&self);
}
