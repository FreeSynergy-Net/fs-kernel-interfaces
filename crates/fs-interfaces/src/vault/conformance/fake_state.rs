//! The state of the fake vault and the one-use objects it hands out.
//!
//! Pattern: Fake (test double) - plain memory shared by every connection; the lease and the field are the private inner objects.

use std::cell::RefCell;
use std::rc::Rc;

use async_trait::async_trait;
use fs_types::contract_name::ProviderName;
use fs_types::{CheckedName, ObjectId, Secret, SecretId};

use super::fake::FakeFlaw;
use super::fixture::WorldEntry;
use crate::vault::{
    AccessKind, AccessName, EntryFacts, EntryKind, EntryLabel, EntryMeta, FieldName, FieldSink,
    LeaseSource, NewEntry, VaultDenied, VaultReason,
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
        }
    }

    pub(super) fn facts(&self) -> EntryFacts {
        EntryFacts {
            kind: self.kind.clone(),
            state: self.state,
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
                    state: EntryState::Active,
                    allowed: Vec::new(),
                    shown: false,
                    value: value.expose_secret().clone(),
                });
                Ok(id)
            }
        }
    }
}
