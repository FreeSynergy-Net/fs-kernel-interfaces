//! The state of the fake vault and the one-use objects it hands out.
//!
//! Pattern: Fake (test double) - plain memory shared by every connection; the lease and the field are the private inner objects.

use std::cell::RefCell;
use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_types::contract_name::ProviderName;
use fs_kernel_types::{CheckedName, ObjectId, Secret, SecretId};

use super::fake::FakeFlaw;
use super::fixture::WorldEntry;
use crate::vault::{
    AccessKind, AccessName, EntryFacts, EntryKind, EntryLabel, EntryMeta, FieldName, FieldSink,
    InputTarget, LeaseSource, NewEntry, PendingInput, PendingSink, VaultDenied, VaultReason,
};
use crate::vault_capnp::EntryState;

pub(super) struct StoredEntry {
    pub(super) id: SecretId,
    pub(super) kind: EntryKind,
    pub(super) label: EntryLabel,
    pub(super) state: EntryState,
    pub(super) allowed: Vec<AccessName>,
    pub(super) shown: bool,
    pub(super) value: Vec<u8>,
    /// Who a pending entry is for (a typed secret of a dialog), until its door claims it.
    pub(super) target: Option<InputTarget>,
    /// A typed secret nobody has claimed yet: service-internal, never on the wire, never in `meta` or `list`.
    pub(super) pending: bool,
}

impl StoredEntry {
    pub(super) fn from_world(e: &WorldEntry, value: &[u8]) -> Self {
        Self {
            id: e.id,
            kind: e.kind.clone(),
            label: EntryLabel::parse("an entry").expect("a label"),
            state: e.state,
            allowed: e.allowed.clone(),
            shown: false,
            value: value.to_vec(),
            target: None,
            pending: false,
        }
    }

    pub(super) fn facts(&self) -> EntryFacts {
        EntryFacts {
            kind: self.kind.clone(),
            // A pending entry is no live entry: the rules see it as switched off.
            state: if self.pending {
                EntryState::Disabled
            } else {
                self.state
            },
            allowed: self.allowed.clone(),
        }
    }

    pub(super) fn meta(&self) -> EntryMeta {
        EntryMeta {
            id: self.id,
            kind: self.kind.clone(),
            label: self.label.clone(),
            state: self.state,
            allowed: self.allowed.clone(),
            shown: self.shown,
        }
    }
}

pub(super) struct State {
    pub(super) entries: Vec<StoredEntry>,
    pub(super) runners: Vec<(ProviderName, Vec<EntryKind>)>,
    pub(super) fields: Vec<(ProviderName, FieldName)>,
    pub(super) locked: bool,
    pub(super) generation: u32,
}

impl State {
    /// The vault's own read of its catalog: the access with the facts it declares, or nothing.
    pub(super) fn resolve(&self, access: &AccessKind) -> Option<AccessKind> {
        let package = access.package()?;
        match access.key() {
            "runner" => {
                let (_, runs) = self.runners.iter().find(|(m, _)| m == package)?;
                Some(access.clone().resolved(runs.clone()))
            }
            "person-field" => {
                let part = access.part()?;
                self.fields
                    .iter()
                    .any(|(p, f)| p == package && f == part)
                    .then(|| access.clone())
            }
            _ => None,
        }
    }

    pub(super) fn position(&self, id: &SecretId) -> Option<usize> {
        self.entries.iter().position(|e| e.id == *id)
    }
}

pub(super) struct FakeLease {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) id: SecretId,
    pub(super) born: u32,
    pub(super) flaw: FakeFlaw,
}

#[async_trait(?Send)]
impl LeaseSource for FakeLease {
    async fn material(self: Box<Self>) -> Result<Secret<Vec<u8>>, VaultDenied> {
        let state = self.state.borrow();
        if state.locked {
            return Err(VaultDenied::because(VaultReason::Locked));
        }
        if state.generation != self.born && self.flaw != FakeFlaw::LeaseLifeIgnored {
            return Err(VaultDenied::because(VaultReason::LeaseUsed));
        }
        let at = state
            .position(&self.id)
            .ok_or_else(VaultDenied::no_access)?;
        Ok(Secret::new(state.entries[at].value.clone()))
    }

    fn release(&mut self) {}
}

pub(super) struct FakeSink {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) target: Result<SecretId, NewEntry>,
    pub(super) flaw: FakeFlaw,
}

#[async_trait(?Send)]
impl FieldSink for FakeSink {
    async fn submit(self: Box<Self>, value: Secret<Vec<u8>>) -> Result<SecretId, VaultDenied> {
        let mut state = self.state.borrow_mut();
        match self.target {
            Ok(id) => {
                let at = state.position(&id).ok_or_else(VaultDenied::no_access)?;
                state.entries[at].value.clone_from(value.expose_secret());
                Ok(id)
            }
            Err(new) => {
                let id = SecretId::new(ObjectId(
                    [100 + u8::try_from(state.entries.len()).unwrap_or(0); 16],
                ));
                state.entries.push(StoredEntry {
                    id,
                    kind: new.kind,
                    label: new.label,
                    // A secret typed FOR a module waits for that module's door; any other new entry is active at once.
                    state: EntryState::Active,
                    pending: new.target.is_some(),
                    allowed: Vec::new(),
                    shown: false,
                    value: value.expose_secret().clone(),
                    target: new.target,
                });
                Ok(id)
            }
        }
    }

    async fn submit_pending(
        self: Box<Self>,
        value: Secret<Vec<u8>>,
    ) -> Result<(SecretId, PendingInput), VaultDenied> {
        let (state, flaw) = (self.state.clone(), self.flaw);
        let id = self.submit(value).await?;
        Ok((
            id,
            PendingInput::from_sink(Box::new(FakePending { state, id, flaw })),
        ))
    }
}

/// The cancel of a pending entry: works only while the entry is still pending, and wipes the value.
pub(super) struct FakePending {
    state: Rc<RefCell<State>>,
    id: SecretId,
    flaw: FakeFlaw,
}

#[async_trait(?Send)]
impl PendingSink for FakePending {
    async fn cancel(self: Box<Self>) -> Result<(), VaultDenied> {
        let mut state = self.state.borrow_mut();
        let at = state
            .position(&self.id)
            .ok_or_else(VaultDenied::no_access)?;
        if !state.entries[at].pending && self.flaw != FakeFlaw::ClaimNotSingleUse {
            return Err(VaultDenied::no_access());
        }
        state.entries[at].pending = false;
        state.entries[at].state = EntryState::Forgotten;
        state.entries[at].value.clear();
        Ok(())
    }
}
