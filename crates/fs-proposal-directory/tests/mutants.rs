//! Mutants of the fake: a provider with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (a provider around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
use async_trait::async_trait;
use fs_fixture_kit::{FixtureSeat, Supported};
use fs_proposal_directory::conformance::{ConformanceFixture, run_conformance};
use fs_proposal_directory::fake::FakeProposals;
use fs_proposal_directory::proposals_v1::*;
use std::sync::{Arc, Mutex};

/// The ways to break a provider.
#[derive(Clone, Copy, Debug)]
enum Fault {
    None,
    IgnoreStaleEdit,
    ForgedCreate,
    OthersMayChange,
    AudienceIgnored,
    OldestFirst,
    LimitIgnored,
    BackToDraft,
    DeleteOpen,
    WriteNotListed,
    NotIdempotent,
    OverBook,
    NoRelease,
    MismatchAccepted,
    PausedBooks,
    ReleaseUnknownFails,
    DraftLeaksGet,
    DraftLeaksSearch,
    OracleEdit,
    OracleState,
    OracleDelete,
    TerminalReopens,
    DraftSkips,
    PausedStuck,
}

#[derive(Clone)]
struct Mutant {
    inner: FakeProposals,
    fault: Fault,
    /// Every proposal ever created, so a mutant can leak or betray what the fake hides.
    seen: Arc<Mutex<Vec<Proposal>>>,
}

impl Mutant {
    fn new(fault: Fault) -> Self {
        Self {
            inner: FakeProposals::new(),
            fault,
            seen: Arc::default(),
        }
    }

    /// A proposal that exists, though the asker may not see it.
    fn known(&self, id: &Reference) -> Option<Proposal> {
        let g = self.seen.lock().unwrap();
        g.iter().find(|p| &p.id == id).cloned()
    }
}

fn forbidden(capability: &'static str) -> Error {
    Error::Forbidden {
        capability,
        why: Denied::NotDecider,
    }
}

fn booked(key: &Key, intent: &Reference, amount: &Measure) -> Booked {
    Booked {
        key: key.clone(),
        intent: intent.clone(),
        amount: amount.clone(),
        at: Utc::from_millis(0),
    }
}

#[async_trait]
impl ProposalSource for Mutant {
    fn capabilities(&self) -> Capabilities {
        let mut c = self.inner.capabilities();
        if matches!(self.fault, Fault::WriteNotListed) {
            c.0.iter_mut()
                .for_each(|(n, on)| *on = *on && n != "proposal.write");
        }
        c
    }
    async fn get(&self, id: &Reference) -> Result<Proposal> {
        match (self.fault, self.inner.get(id).await) {
            (Fault::DraftLeaksGet, Err(Error::NotFound)) => self
                .known(id)
                .filter(|p| p.state == ProposalState::Draft)
                .ok_or(Error::NotFound),
            (_, other) => other,
        }
    }
    async fn search(
        &self,
        q: &ProposalQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Proposal>> {
        match self.fault {
            Fault::OldestFirst => {
                let mut p = self.inner.search(q, from, limit).await?;
                p.items.reverse();
                Ok(p)
            }
            Fault::LimitIgnored => self.inner.search(q, from, 1000).await,
            Fault::DraftLeaksSearch => {
                let mut p = self.inner.search(q, from, limit).await?;
                let leaked: Vec<Proposal> = self
                    .seen
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|d| {
                        q.state == Some(ProposalState::Draft) && d.state == ProposalState::Draft
                    })
                    .filter(|d| p.items.iter().all(|i| i.id != d.id))
                    .cloned()
                    .collect();
                p.items.extend(leaked);
                Ok(p)
            }
            _ => self.inner.search(q, from, limit).await,
        }
    }
    async fn create(&self, mut draft: ProposalDraft) -> Result<Proposal> {
        if matches!(self.fault, Fault::AudienceIgnored) {
            draft.audience = Audience::Public;
        }
        let made = self.inner.create(draft.clone()).await;
        if matches!(self.fault, Fault::ForgedCreate) && matches!(made, Err(Error::Forbidden { .. }))
        {
            assert!(self.inner.act_as(&draft.attributed_to).await.is_done());
            return self.inner.create(draft).await;
        }
        if let Ok(p) = &made {
            self.seen.lock().unwrap().push(p.clone());
        }
        made
    }
    async fn edit(&self, id: &Reference, base: Revision, patch: ProposalPatch) -> Result<Proposal> {
        match self.fault {
            Fault::IgnoreStaleEdit => {
                let now = self.inner.get(id).await?.revision;
                self.inner.edit(id, now, patch).await
            }
            Fault::OthersMayChange => match self.inner.edit(id, base, patch).await {
                Err(Error::Forbidden { .. }) => self.inner.get(id).await,
                other => other,
            },
            Fault::OracleEdit => match self.inner.edit(id, base, patch).await {
                Err(Error::NotFound) if self.known(id).is_some() => {
                    Err(forbidden("proposal.write"))
                }
                other => other,
            },
            _ => self.inner.edit(id, base, patch).await,
        }
    }
    async fn set_state(
        &self,
        id: &Reference,
        base: Revision,
        to: ProposalState,
    ) -> Result<Proposal> {
        let before = self.inner.get(id).await.ok().map(|p| p.state);
        match (self.fault, self.inner.set_state(id, base, to).await) {
            (Fault::OthersMayChange, Err(Error::Forbidden { .. }))
            | (Fault::BackToDraft, Err(Error::Conflict(Clash::WrongState))) => {
                self.inner.get(id).await
            }
            (Fault::OracleState, Err(Error::NotFound)) if self.known(id).is_some() => {
                Err(forbidden("proposal.state"))
            }
            (Fault::TerminalReopens, Err(Error::Conflict(Clash::WrongState)))
                if matches!(
                    before,
                    Some(ProposalState::Closed | ProposalState::Withdrawn)
                ) =>
            {
                self.inner.get(id).await
            }
            (Fault::DraftSkips, Err(Error::Conflict(Clash::WrongState)))
                if before == Some(ProposalState::Draft) =>
            {
                self.inner.get(id).await
            }
            (Fault::PausedStuck, Ok(_))
                if before == Some(ProposalState::Paused) && to == ProposalState::Closed =>
            {
                Err(Error::Conflict(Clash::WrongState))
            }
            (_, other) => other,
        }
    }
    async fn delete_draft(&self, id: &Reference, base: Revision) -> Result<()> {
        match (self.fault, self.inner.delete_draft(id, base).await) {
            (Fault::OthersMayChange, Err(Error::Forbidden { .. }))
            | (Fault::DeleteOpen, Err(Error::Conflict(Clash::WrongState))) => Ok(()),
            (Fault::OracleDelete, Err(Error::NotFound)) if self.known(id).is_some() => {
                Err(forbidden("proposal.write"))
            }
            (_, other) => other,
        }
    }
}

#[async_trait]
impl IntentQuantity for Mutant {
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked> {
        let before = self.inner.booked(key).await?;
        let r = self.inner.commit(intent, key, amount).await;
        match (self.fault, r) {
            (Fault::NotIdempotent, Ok(_)) if before.is_some() => {
                Err(Error::Conflict(Clash::HoldMismatch))
            }
            (Fault::OverBook, Err(Error::Conflict(Clash::NotEnough { .. })))
            | (Fault::PausedBooks, Err(Error::Conflict(Clash::WrongState))) => {
                Ok(booked(key, intent, amount))
            }
            (Fault::MismatchAccepted, Err(Error::Conflict(Clash::HoldMismatch))) => {
                Ok(before.unwrap_or_else(|| booked(key, intent, amount)))
            }
            (_, other) => other,
        }
    }
    async fn release(&self, key: &Key) -> Result<()> {
        match self.fault {
            Fault::NoRelease => Ok(()),
            Fault::ReleaseUnknownFails if self.inner.booked(key).await?.is_none() => {
                Err(Error::NotFound)
            }
            _ => self.inner.release(key).await,
        }
    }
    async fn booked(&self, key: &Key) -> Result<Option<Booked>> {
        self.inner.booked(key).await
    }
}

#[async_trait]
impl FixtureSeat<PersonRef> for Mutant {
    async fn act_as(&self, who: &PersonRef) -> Supported {
        self.inner.act_as(who).await
    }
}

impl ConformanceFixture for Mutant {
    fn source(&self) -> Box<dyn ProposalSource> {
        Box::new(self.clone())
    }
    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        Some(Box::new(self.clone()))
    }
}

/// Every fault with a start of the rule that must fail because of it.
const MUTANTS: [(Fault, &str); 23] = [
    (Fault::IgnoreStaleEdit, "edit: an old base"),
    (Fault::ForgedCreate, "create: for somebody else"),
    (Fault::OthersMayChange, "edit: another person"),
    (
        Fault::AudienceIgnored,
        "get: a proposal the person may not read",
    ),
    (Fault::OldestFirst, "search: newest first"),
    (Fault::LimitIgnored, "search: the limit"),
    (Fault::BackToDraft, "set_state: Open back to Draft"),
    (Fault::DeleteOpen, "delete_draft: an open proposal"),
    (Fault::WriteNotListed, "null object: create"),
    (
        Fault::NotIdempotent,
        "commit: the same key with the same values",
    ),
    (Fault::OverBook, "commit: more than is left"),
    (Fault::NoRelease, "release: the key is not booked"),
    (
        Fault::MismatchAccepted,
        "commit: the same key with other values",
    ),
    (Fault::PausedBooks, "commit: a paused proposal"),
    (
        Fault::ReleaseUnknownFails,
        "release: a key that is not booked",
    ),
    (Fault::DraftLeaksGet, "get: a draft of another person"),
    (Fault::DraftLeaksSearch, "search: a draft of another person"),
    (
        Fault::OracleEdit,
        "edit: a proposal the person may not read",
    ),
    (
        Fault::OracleState,
        "set_state: a proposal the person may not read",
    ),
    (
        Fault::OracleDelete,
        "delete_draft: a proposal the person may not read",
    ),
    (Fault::TerminalReopens, "set_state: Closed is terminal"),
    (Fault::DraftSkips, "set_state: Draft to"),
    (Fault::PausedStuck, "set_state: Paused to Closed"),
];

#[tokio::test]
async fn the_wrapper_without_a_fault_passes() {
    let r = run_conformance(&Mutant::new(Fault::None)).await;
    assert!(r.failures().is_empty(), "{:#?}", r.failures());
    assert_eq!(r.skipped().len(), 1, "{:#?}", r.skipped());
}

#[tokio::test]
async fn every_mutant_is_noticed_by_its_rule() {
    for (fault, rule) in MUTANTS {
        let report = run_conformance(&Mutant::new(fault)).await;
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}
