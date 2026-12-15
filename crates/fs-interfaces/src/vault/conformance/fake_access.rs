//! The access of the fake vault and its state.
//!
//! Pattern: Proxy (Capability) - does the work, asks the rules first. A refusal never names the entry (hidden and absent are one answer).

use std::cell::RefCell;
use std::rc::Rc;

use async_trait::async_trait;
use fs_kernel_decision::{Decide, Ruling};
use fs_types::contract_name::ProviderName;
use fs_types::{CheckedName, ObjectId, Secret, SecretId};

use super::fake::{FakeFlaw, FakeRules, FakeVault};
use super::fixture::WorldEntry;
use crate::object::Stamped;
use crate::vault::{
    AccessKind, AccessName, EntryFacts, EntryKind, EntryLabel, EntryMeta, FieldName, FieldSink,
    Lease, LeaseSource, NewEntry, Purpose, SecretField, VaultAccess, VaultAction, VaultAsk,
    VaultDenied, VaultReason,
};
use crate::vault_capnp::EntryState;

pub(super) struct StoredEntry {
    id: SecretId,
    kind: EntryKind,
    label: EntryLabel,
    state: EntryState,
    allowed: Vec<AccessName>,
    shown: bool,
    value: Vec<u8>,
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

    fn facts(&self) -> EntryFacts {
        EntryFacts {
            kind: self.kind.clone(),
            state: self.state,
            allowed: self.allowed.clone(),
        }
    }

    fn meta(&self) -> EntryMeta {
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

    fn position(&self, id: &SecretId) -> Option<usize> {
        self.entries.iter().position(|e| e.id == *id)
    }
}

struct FakeLease {
    state: Rc<RefCell<State>>,
    id: SecretId,
    born: u32,
    flaw: FakeFlaw,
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

struct FakeSink {
    state: Rc<RefCell<State>>,
    target: Result<SecretId, NewEntry>,
}

#[async_trait(?Send)]
impl FieldSink for FakeSink {
    async fn submit(self: Box<Self>, value: Secret<Vec<u8>>) -> Result<SecretId, VaultDenied> {
        let mut state = self.state.borrow_mut();
        match self.target {
            Ok(id) => {
                let at = state.position(&id).ok_or_else(VaultDenied::no_access)?;
                state.entries[at].value = value.expose_secret().clone();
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

pub(super) struct FakeAccess {
    vault: FakeVault,
    access: AccessKind,
    rules: FakeRules,
}

impl FakeAccess {
    pub(super) fn new(vault: FakeVault, access: AccessKind) -> Self {
        let rules = FakeRules::with_flaw(vault.flaw());
        Self {
            vault,
            access,
            rules,
        }
    }

    /// Asks the rules; `Ok(index)` only for a yes (or the flaw). Hidden and absent are the same no.
    fn ask(
        &self,
        action: VaultAction,
        id: Option<&SecretId>,
        new_kind: Option<&EntryKind>,
    ) -> Result<Option<usize>, VaultDenied> {
        let state = self.vault.state();
        let state = state.borrow();
        if state.locked {
            return Err(VaultDenied::because(VaultReason::Locked));
        }
        let at = id
            .map(|i| state.position(i).ok_or_else(VaultDenied::no_access))
            .transpose()?;
        let facts = at.map_or_else(
            || EntryFacts {
                kind: new_kind
                    .cloned()
                    .unwrap_or_else(|| EntryKind::parse("vault").expect("a kind")),
                state: EntryState::Active,
                allowed: Vec::new(),
            },
            |i| state.entries[i].facts(),
        );
        match self
            .rules
            .decide(&VaultAsk::new(action, &facts, &self.access))
        {
            Ruling::Yes(_) => Ok(at),
            Ruling::NotYet(_) if self.vault.flaw() == FakeFlaw::NotYetOpens => Ok(at),
            Ruling::NotYet(_) => Err(VaultDenied::not_yet()),
            Ruling::No(denied) => Err(denied),
            Ruling::Nothing => Err(VaultDenied::no_access()),
        }
    }

    fn change(&self, at: Option<usize>, f: impl FnOnce(&mut StoredEntry)) {
        if let Some(i) = at {
            f(&mut self.vault.state().borrow_mut().entries[i]);
        }
    }

    fn sink(&self, target: Result<SecretId, NewEntry>) -> SecretField {
        SecretField::from_sink(Box::new(FakeSink {
            state: self.vault.state(),
            target,
        }))
    }
}

#[async_trait(?Send)]
impl VaultAccess for FakeAccess {
    async fn lease(&self, id: &SecretId, _: &Purpose, _: &Stamped) -> Result<Lease, VaultDenied> {
        self.ask(VaultAction::Lease, Some(id), None)?;
        let born = self.vault.state().borrow().generation;
        let source = FakeLease {
            state: self.vault.state(),
            id: *id,
            born,
            flaw: self.vault.flaw(),
        };
        Ok(Lease::from_source(Box::new(source)))
    }

    async fn show_once(&self, id: &SecretId, _: &Stamped) -> Result<Secret<Vec<u8>>, VaultDenied> {
        let at = self
            .ask(VaultAction::ShowOnce, Some(id), None)?
            .ok_or_else(VaultDenied::no_access)?;
        let shared = self.vault.state();
        let mut state = shared.borrow_mut();
        if state.entries[at].shown {
            return Err(VaultDenied::no_access());
        }
        state.entries[at].shown = true;
        Ok(Secret::new(state.entries[at].value.clone()))
    }

    async fn input(&self, entry: &NewEntry, _: &Stamped) -> Result<SecretField, VaultDenied> {
        self.ask(VaultAction::Input, None, Some(&entry.kind))?;
        Ok(self.sink(Err(entry.clone())))
    }

    async fn generate(
        &self,
        entry: &NewEntry,
        bytes: u16,
        _: &Stamped,
    ) -> Result<SecretId, VaultDenied> {
        self.ask(VaultAction::Generate, None, Some(&entry.kind))?;
        let sink = self.sink(Err(entry.clone()));
        sink.submit(Secret::new(vec![7; usize::from(bytes)])).await
    }

    async fn rotate(&self, id: &SecretId, _: &Stamped) -> Result<SecretField, VaultDenied> {
        let at = self.ask(VaultAction::Rotate, Some(id), None)?;
        self.change(at, |e| e.state = EntryState::Rotating);
        Ok(self.sink(Ok(*id)))
    }

    async fn confirm(&self, id: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::Confirm, Some(id), None)?;
        self.change(at, |e| e.state = EntryState::Active);
        Ok(())
    }

    async fn cancel_rotate(&self, id: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::CancelRotate, Some(id), None)?;
        self.change(at, |e| e.state = EntryState::Active);
        Ok(())
    }

    async fn disable(&self, id: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::Disable, Some(id), None)?;
        self.change(at, |e| e.state = EntryState::Disabled);
        Ok(())
    }

    async fn enable(&self, id: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::Enable, Some(id), None)?;
        self.change(at, |e| e.state = EntryState::Active);
        Ok(())
    }

    async fn forget(&self, id: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::Forget, Some(id), None)?;
        self.change(at, |e| {
            e.state = EntryState::Forgotten;
            e.value.clear();
        });
        Ok(())
    }

    async fn meta(&self, id: &SecretId, _: &Stamped) -> Result<EntryMeta, VaultDenied> {
        let at = self
            .ask(VaultAction::Meta, Some(id), None)?
            .ok_or_else(VaultDenied::no_access)?;
        Ok(self.vault.state().borrow().entries[at].meta())
    }

    async fn list(&self, _: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        self.ask(VaultAction::List, None, None)?;
        Ok(self
            .vault
            .state()
            .borrow()
            .entries
            .iter()
            .map(StoredEntry::meta)
            .collect())
    }

    async fn allow(
        &self,
        id: &SecretId,
        access: &AccessName,
        _: &Stamped,
    ) -> Result<(), VaultDenied> {
        let at = self.ask(VaultAction::Allow, Some(id), None)?;
        self.change(at, |e| e.allowed.push(access.clone()));
        Ok(())
    }
}
