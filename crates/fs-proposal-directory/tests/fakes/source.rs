//! The fake `ProposalSource` of the kit test.
//! Pattern: Fake (test double) with switchable faults.
use std::sync::Mutex;

use super::Fault;
use crate::common::proposal;
use fs_proposal_directory::conformance::{SourceCase, SourceFixture};
use fs_proposal_directory::proposals_v1::*;

pub(crate) fn id(text: &str) -> Reference {
    Reference::parse(text).unwrap()
}

const HIDDEN: &str = "https://market.example/proposals/hidden";

pub(crate) struct Source {
    pub(crate) fault: Fault,
    writes: bool,
    held: Mutex<Vec<Proposal>>,
    case: SourceCase,
}

fn draft(owner: &str) -> ProposalDraft {
    let p = proposal();
    ProposalDraft {
        purpose: p.purpose,
        name: p.name,
        content: p.content,
        attributed_to: PersonRef {
            id: id(owner),
            ..p.attributed_to
        },
        audience: p.audience,
        context: None,
        location: None,
        terms: p.terms,
        primary: p.primary,
        reciprocal: p.reciprocal,
        unit_based: true,
        valid: None,
        cost_options: CostOptions::default(),
        adjustments_after_partial_cancel: AfterPartialCancel::default(),
    }
}

impl Source {
    pub(crate) fn new(writes: bool) -> Self {
        let mut hidden = proposal();
        hidden.id = id(HIDDEN);
        let mut second = proposal();
        second.id = id("https://market.example/proposals/p2");
        Self {
            fault: Fault::None,
            writes,
            held: Mutex::new(vec![proposal(), second, hidden]),
            case: SourceCase {
                readable: proposal().id,
                hidden: id(HIDDEN),
                absent: id("https://market.example/proposals/none"),
                draft: draft("https://market.example/users/alice"),
                foreign: draft("https://market.example/users/bob"),
            },
        }
    }
    fn may_write(&self) -> Result<()> {
        if self.writes || self.fault == Fault::WritesAlthoughOff {
            Ok(())
        } else {
            Err(Error::unsupported("proposal.write"))
        }
    }
    fn change(
        &self,
        id: &Reference,
        base: Revision,
        ignore: Fault,
        with: impl FnOnce(&mut Proposal),
    ) -> Result<Proposal> {
        let mut held = self.held.lock().unwrap();
        let p = held
            .iter_mut()
            .find(|p| p.id == *id)
            .ok_or(Error::NotFound)?;
        if p.revision != base && self.fault != ignore {
            return Err(Error::Conflict(Clash::StaleRevision));
        }
        with(p);
        p.revision = Revision(p.revision.0 + 1);
        Ok(p.clone())
    }
}

#[async_trait::async_trait]
impl ProposalSource for Source {
    fn capabilities(&self) -> Capabilities {
        let skip = usize::from(self.fault == Fault::ForgetsCapability);
        Capabilities(
            CAPABILITIES
                .iter()
                .skip(skip)
                .map(|c| ((*c).to_owned(), self.writes || *c == "proposal.read"))
                .collect(),
        )
    }
    async fn get(&self, wanted: &Reference) -> Result<Proposal> {
        let hidden = *wanted == id(HIDDEN) && self.fault != Fault::ShowsHidden;
        if hidden || self.fault == Fault::ReadsNothing {
            return Err(Error::NotFound);
        }
        let held = self.held.lock().unwrap();
        held.iter()
            .find(|p| p.id == *wanted)
            .cloned()
            .ok_or(Error::NotFound)
    }
    async fn search(
        &self,
        query: &ProposalQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Proposal>> {
        let found: Vec<Proposal> = self
            .held
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.id != id(HIDDEN) || self.fault == Fault::ListsHidden)
            .filter(|p| {
                self.fault == Fault::IgnoresPurpose
                    || query.purpose.is_none_or(|purpose| p.purpose == purpose)
            })
            .cloned()
            .collect();
        let start: usize = from.map_or(0, |c| c.0.parse().unwrap());
        let size = if self.fault == Fault::IgnoresLimit {
            found.len()
        } else {
            limit as usize
        };
        let end = (start + size).min(found.len());
        Ok(Page {
            next: (end < found.len()).then(|| PageCursor(end.to_string())),
            items: found[start..end].to_vec(),
        })
    }
    async fn create(&self, draft: ProposalDraft) -> Result<Proposal> {
        self.may_write()?;
        if draft.attributed_to != self.case.draft.attributed_to
            && self.fault != Fault::ForeignAllowed
        {
            return Err(Error::Forbidden {
                capability: "proposal.write",
                why: Denied::NotDecider,
            });
        }
        let mut held = self.held.lock().unwrap();
        let mut new = proposal();
        new.id = id(&format!(
            "https://market.example/proposals/new{}",
            held.len()
        ));
        new.name = draft.name;
        new.attributed_to = draft.attributed_to;
        new.state = if self.fault == Fault::NewIsOpen {
            ProposalState::Open
        } else {
            ProposalState::Draft
        };
        held.push(new.clone());
        Ok(new)
    }
    async fn edit(&self, id: &Reference, base: Revision, patch: ProposalPatch) -> Result<Proposal> {
        self.may_write()?;
        self.change(id, base, Fault::IgnoresRevision, |p| {
            if let Some(name) = patch.name {
                p.name = name;
            }
        })
    }
    async fn set_state(
        &self,
        id: &Reference,
        base: Revision,
        to: ProposalState,
    ) -> Result<Proposal> {
        self.may_write()?;
        self.change(id, base, Fault::IgnoresStateRevision, |p| p.state = to)
    }
    async fn delete_draft(&self, id: &Reference, base: Revision) -> Result<()> {
        self.may_write()?;
        self.change(id, base, Fault::IgnoresRevision, |_| {})?;
        if self.fault != Fault::KeepsDeleted {
            self.held.lock().unwrap().retain(|p| p.id != *id);
        }
        Ok(())
    }
}

impl SourceFixture for Source {
    fn source(&self) -> &dyn ProposalSource {
        self
    }
    fn case(&self) -> &SourceCase {
        &self.case
    }
}
