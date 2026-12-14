//! `ProposalSource` of the fake.
//!
//! Pattern: Fake behind the Repository trait; the state table of the draft 3.3 lives here as one function.

use super::state::{FakeProposals, Inner};
use crate::proposals_v1::{
    CAPABILITIES, Capabilities, Clash, Denied, Error, Page, PageCursor, Proposal, ProposalDraft,
    ProposalPatch, ProposalQuery, ProposalSource, ProposalState, Reference, Result, Revision,
};
use async_trait::async_trait;
use fs_types::{BasicValue, Decimal, Measure};

/// The transitions of the state table.
fn allowed(from: ProposalState, to: ProposalState) -> bool {
    use ProposalState::{Closed, Draft, Open, Paused, Withdrawn};
    matches!(
        (from, to),
        (Draft, Open | Withdrawn)
            | (Open, Paused | Closed | Withdrawn)
            | (Paused, Open | Closed | Withdrawn)
    )
}

impl Inner {
    /// The index of a proposal the asker may read.
    fn find(&self, id: &Reference, asker: &crate::proposals_v1::PersonRef) -> Result<usize> {
        self.items
            .iter()
            .position(|p| &p.id == id && self.view(p, asker).is_some())
            .ok_or(Error::NotFound)
    }

    /// The index of a proposal the asker may change: only the owner.
    fn find_mine(
        &self,
        id: &Reference,
        asker: &crate::proposals_v1::PersonRef,
        capability: &'static str,
        base: Revision,
    ) -> Result<usize> {
        let i = self.find(id, asker)?;
        if self.items[i].attributed_to.id != asker.id {
            return Err(Error::Forbidden {
                capability,
                why: Denied::NotDecider,
            });
        }
        if self.items[i].revision != base {
            return Err(Error::Conflict(Clash::StaleRevision));
        }
        Ok(i)
    }

    fn matches(p: &Proposal, q: &ProposalQuery) -> bool {
        q.purpose.is_none_or(|v| v == p.purpose)
            && q.state.is_none_or(|v| v == p.state)
            && q.attributed_to
                .as_ref()
                .is_none_or(|v| v.id == p.attributed_to.id)
            && q.context
                .as_ref()
                .is_none_or(|v| p.context.as_ref() == Some(v))
            && q.conforms_to
                .as_ref()
                .is_none_or(|v| &p.primary.conforms_to == v)
            && q.text.as_ref().is_none_or(|t| p.name == *t)
    }
}

#[async_trait]
impl ProposalSource for FakeProposals {
    fn capabilities(&self) -> Capabilities {
        Capabilities(
            CAPABILITIES
                .iter()
                .map(|c| ((*c).to_owned(), true))
                .collect(),
        )
    }

    async fn get(&self, id: &Reference) -> Result<Proposal> {
        let g = self.lock();
        let who = g.asker("proposal.read")?;
        let i = g.find(id, &who)?;
        g.view(&g.items[i], &who).ok_or(Error::NotFound)
    }

    async fn search(
        &self,
        query: &ProposalQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Proposal>> {
        let g = self.lock();
        let who = g.asker("proposal.read")?;
        let skip = from.and_then(|c| c.0.parse::<usize>().ok()).unwrap_or(0);
        let all: Vec<Proposal> = g
            .items
            .iter()
            .rev()
            .filter(|p| Inner::matches(p, query))
            .filter_map(|p| g.view(p, &who))
            .collect();
        let take = usize::try_from(limit).unwrap_or(usize::MAX);
        let items: Vec<Proposal> = all.iter().skip(skip).take(take).cloned().collect();
        let end = skip.saturating_add(items.len());
        let next = (end < all.len()).then(|| PageCursor(end.to_string()));
        Ok(Page { items, next })
    }

    async fn create(&self, draft: ProposalDraft) -> Result<Proposal> {
        let mut g = self.lock();
        let who = g.asker("proposal.write")?;
        if who.id != draft.attributed_to.id {
            return Err(Error::Forbidden {
                capability: "proposal.write",
                why: Denied::NotDecider,
            });
        }
        let n = g.tick();
        let id = Reference::parse(&format!("https://fake.example/proposals/{n}"))
            .map_err(|_| Error::NotFound)?;
        let zero = Measure::new(Decimal::from_i64(0), draft.primary.amount.unit.clone());
        let p = Proposal {
            id,
            revision: Revision(1),
            purpose: draft.purpose,
            name: draft.name,
            content: draft.content,
            attributed_to: draft.attributed_to,
            audience: draft.audience,
            context: draft.context,
            location: draft.location,
            terms: draft.terms,
            primary: draft.primary,
            reciprocal: draft.reciprocal,
            unit_based: draft.unit_based,
            valid: draft.valid,
            cost_options: draft.cost_options,
            adjustments_after_partial_cancel: draft.adjustments_after_partial_cancel,
            state: ProposalState::Draft,
            published: None,
            committed: zero,
        };
        g.items.push(p.clone());
        Ok(p)
    }

    async fn edit(&self, id: &Reference, base: Revision, patch: ProposalPatch) -> Result<Proposal> {
        let mut g = self.lock();
        let who = g.asker("proposal.write")?;
        let i = g.find_mine(id, &who, "proposal.write", base)?;
        let p = &mut g.items[i];
        if let Some(v) = patch.name {
            p.name = v;
        }
        if let Some(v) = patch.content {
            p.content = v;
        }
        if let Some(v) = patch.audience {
            p.audience = v;
        }
        if let Some(v) = patch.terms {
            p.terms = v;
        }
        if let Some(v) = patch.primary {
            p.primary = v;
        }
        p.revision = Revision(p.revision.0 + 1);
        Ok(p.clone())
    }

    async fn set_state(
        &self,
        id: &Reference,
        base: Revision,
        to: ProposalState,
    ) -> Result<Proposal> {
        let mut g = self.lock();
        let who = g.asker("proposal.state")?;
        let i = g.find_mine(id, &who, "proposal.state", base)?;
        let p = &mut g.items[i];
        if !allowed(p.state, to) {
            return Err(Error::Conflict(Clash::WrongState));
        }
        p.state = to;
        p.revision = Revision(p.revision.0 + 1);
        Ok(p.clone())
    }

    async fn delete_draft(&self, id: &Reference, base: Revision) -> Result<()> {
        let mut g = self.lock();
        let who = g.asker("proposal.write")?;
        let i = g.find_mine(id, &who, "proposal.write", base)?;
        if g.items[i].state != ProposalState::Draft {
            return Err(Error::Conflict(Clash::WrongState));
        }
        g.items.remove(i);
        Ok(())
    }
}
