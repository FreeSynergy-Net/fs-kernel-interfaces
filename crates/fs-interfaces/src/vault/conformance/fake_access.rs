//! The access of the fake vault.
//!
//! Pattern: Proxy (Capability) - does the work, asks the rules first. A refusal never names the entry (hidden and absent are one answer).

use async_trait::async_trait;
use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_types::{CheckedName, Secret, SecretId};

use super::fake::{FakeFlaw, FakeRules, FakeVault};
use super::fake_state::{FakeLease, FakeSink, StoredEntry};
use crate::object::Stamped;
use crate::vault::{
    AccessKind, AccessName, EntryFacts, EntryKind, EntryMeta, Lease, NewEntry, Purpose,
    SecretField, VaultAccess, VaultAction, VaultAsk, VaultDenied, VaultReason,
};
use crate::vault_capnp::EntryState;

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
            flaw: self.vault.flaw(),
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
        let state = self.vault.state();
        let state = state.borrow();
        // A pending entry answers like an unknown id.
        if state.entries[at].pending {
            return Err(VaultDenied::no_access());
        }
        Ok(state.entries[at].meta())
    }

    async fn list(&self, _: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        self.ask(VaultAction::List, None, None)?;
        Ok(self
            .vault
            .state()
            .borrow()
            .entries
            .iter()
            .filter(|e| !e.pending)
            .map(StoredEntry::meta)
            .collect())
    }

    async fn claim_input(&self, id: &SecretId, stamped: &Stamped) -> Result<(), VaultDenied> {
        // Everything but a clean claim answers like an unknown id.
        self.ask(VaultAction::ClaimInput, Some(id), None)?;
        let shared = self.vault.state();
        let mut state = shared.borrow_mut();
        let at = state.position(id).ok_or_else(VaultDenied::no_access)?;
        let entry = &mut state.entries[at];
        // The target is the door AND the command: the stamp of the claim names the command of the module.
        let mine = entry.target.as_ref().is_some_and(|t| {
            Some(&t.door) == self.access.name()
                && t.command.as_str() == stamped.command().what.command
        }) || self.vault.flaw() == FakeFlaw::ClaimIgnoresTarget;
        let open = entry.pending
            || (self.vault.flaw() == FakeFlaw::ClaimNotSingleUse && entry.target.is_some());
        if !open || !mine {
            return Err(VaultDenied::no_access());
        }
        // Pending -> usable, once, and only by this door (the person's submit was the consent).
        entry.pending = false;
        entry.state = EntryState::Active;
        if let Some(name) = self.access.name() {
            entry.allowed.push(name.clone());
        }
        Ok(())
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
