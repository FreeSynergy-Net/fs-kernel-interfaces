//! The vault access contract (V0-a): who may use a secret, as values and capabilities. The wire form is `vault.capnp`.
//!
//! * [`VaultRules`] - a `Decide` over a [`VaultAsk`] answering [`Granted`] or [`VaultDenied`]. Service side, pure, fails closed.
//! * [`VaultAccess`] - the capability of ONE introduced connection (fourteen methods, each with the door-made `&Stamped`);
//!   [`VaultRoot`] - what a connection holds before: `introduce` once, and `lock`.
//! * [`NoVaultAccess`] - the Null Object for every seat, run, step and description without a door.
//! * [`HostVaultAccess`] - the host Decorator that answers from the stamp first (person in person, permit-profile line, stamp window).
//! * [`AccessKinds`] - the registry of access kinds (`person-field`, `runner`); a spec text is parsed ONCE into an [`AccessKind`].
//! * [`CatalogReader`] - the ONE reader of `vault.runs_with` in an installed catalog (a runner only from its own catalog); fails closed.
//! * [`WordMatcher`] - the ONE matcher of the vault words a description, step or run may never name (`VAULT_REFUSED_WORDS`, data); [`VaultWord`] is its typed answer.
//! * [`Lease`] and [`SecretField`] - one-use capabilities; values: [`Purpose`], [`FieldName`], [`EntryKind`], [`EntryLabel`], [`AccessName`].
//!
//! * Feature `conformance`: [`conformance::run_vault_access_conformance`] (rows K1..K13) with a fake vault and its flaws.
//!
//! Deliberately not here: the sealed value (vault-private, `fs-module-vault`), the service, the store, `Start`
//! plumbing (fs-rpc V0-b), the gate rows (V0-d). Honest limit: no border between programs of one OS user; the host is believed
//! as far as `introduce`.
//!
//! Pattern: Capability + Null Object + Specification (the rules decide on the decision standard; the access does the work).

mod access;
mod access_kind;
mod action;
mod ask;
mod catalog;
mod denied;
mod host;
mod lease;
mod names;
mod no_access;
mod purpose;
mod window;
mod word;
mod words;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use access::{EntryMeta, InputTarget, NewEntry, VaultAccess, VaultRoot};
pub use access_kind::{
    ACCESS_NAME_MAX, AccessKind, AccessKindDef, AccessKinds, AccessName, PersonFieldKind,
    RunnerKind,
};
pub use action::VaultAction;
pub use ask::{EntryFacts, VAULT_CONSENT, VaultAsk, VaultRules, consent_needed};
pub use catalog::{CatalogProblem, CatalogReader, StandardCatalogReader};
pub use denied::{Granted, VaultDenied, VaultReason};
pub use host::{HostParts, HostVaultAccess, RunAsk, RunPermits, StampClock, SystemClock};
pub use lease::{FieldSink, Lease, LeaseSource, PendingInput, PendingSink, SecretField};
pub use names::{EntryKind, EntryLabel, FieldName, LABEL_MAX};
pub use no_access::NoVaultAccess;
pub use purpose::{PURPOSE_MAX, Purpose};
pub use window::{StampWindow, VAULT_ACCESS_SOURCE, VaultSettings, VaultSettingsProblem};
pub use word::VaultWord;
pub use words::{VAULT_REFUSED_WORDS, VaultWords, WordMatcher};
