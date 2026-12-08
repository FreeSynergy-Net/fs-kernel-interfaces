//! The two kits run over a fake provider, and every row is proven to fail on a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants).
mod common;
use std::sync::Mutex;

use common::{eur, one, proposal};
use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove, run};
use fs_proposal_directory::conformance::{
    QuantityCase, QuantityFixture, QuantitySuite, SourceCase, SourceFixture, SourceSuite,
    quantity_rows as q, source_rows as s,
};
use fs_proposal_directory::proposals_v1::*;

/// What a wrong provider does wrong: one per mutant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fault {
    None,
    ForgetsCapability,
    ReadsNothing,
    ShowsHidden,
    ListsHidden,
    IgnoresPurpose,
    IgnoresLimit,
    WritesAlthoughOff,
    NewIsOpen,
    ForeignAllowed,
    IgnoresRevision,
    IgnoresStateRevision,
    KeepsDeleted,
    InventsBookings,
    ForgetsBookings,
    CountsTwice,
    OverwritesKey,
    NoLimit,
    LimitPerKey,
    KeepsReleased,
    BooksClosed,
}

fn id(text: &str) -> Reference {
    Reference::parse(text).unwrap()
}

const HIDDEN: &str = "https://market.example/proposals/hidden";

struct Source {
    fault: Fault,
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
    fn new(writes: bool) -> Self {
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

/// A capacity of 3: `amount` 2 fits once, `other` 1, `too_much` 4.
struct Ledger {
    fault: Fault,
    booked: Mutex<Vec<Booked>>,
    case: QuantityCase,
}

impl Ledger {
    fn new() -> Self {
        Self {
            fault: Fault::None,
            booked: Mutex::new(Vec::new()),
            case: QuantityCase {
                intent: id("https://market.example/intents/open"),
                amount: one("2"),
                other: one("1"),
                too_much: one("4"),
                closed: Some(id("https://market.example/intents/closed")),
            },
        }
    }
}

#[async_trait::async_trait]
impl IntentQuantity for Ledger {
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked> {
        if Some(intent) == self.case.closed.as_ref() && self.fault != Fault::BooksClosed {
            return Err(Error::Conflict(Clash::WrongState));
        }
        let mut booked = self.booked.lock().unwrap();
        if let Some(at) = booked.iter().position(|b| b.key == *key) {
            if booked[at].amount != *amount && self.fault != Fault::OverwritesKey {
                return Err(Error::Conflict(Clash::HoldMismatch));
            }
            if self.fault != Fault::CountsTwice {
                booked[at].amount = amount.clone();
                return Ok(booked[at].clone());
            }
        }
        let mut used = amount.clone();
        if self.fault != Fault::LimitPerKey {
            for b in booked.iter().filter(|b| b.intent == *intent) {
                used = used.checked_add(&b.amount).unwrap();
            }
        }
        let over = used.compare(&one("3")).unwrap() == std::cmp::Ordering::Greater;
        if over && self.fault != Fault::NoLimit {
            return Err(Error::Conflict(Clash::NotEnough {
                positions: vec![key.position],
            }));
        }
        let new = Booked {
            key: key.clone(),
            intent: intent.clone(),
            amount: amount.clone(),
            at: Utc::parse("2026-12-08T00:00:00Z").unwrap(),
        };
        if self.fault != Fault::ForgetsBookings {
            booked.push(new.clone());
        }
        Ok(new)
    }
    async fn release(&self, key: &Key) -> Result<()> {
        if self.fault != Fault::KeepsReleased {
            let mut booked = self.booked.lock().unwrap();
            if let Some(at) = booked.iter().position(|b| b.key == *key) {
                booked.remove(at);
            }
        }
        Ok(())
    }
    async fn booked(&self, key: &Key) -> Result<Option<Booked>> {
        if self.fault == Fault::InventsBookings {
            return Ok(Some(Booked {
                key: key.clone(),
                intent: self.case.intent.clone(),
                amount: eur("1"),
                at: Utc::parse("2026-12-08T00:00:00Z").unwrap(),
            }));
        }
        let booked = self.booked.lock().unwrap();
        Ok(booked.iter().find(|b| b.key == *key).cloned())
    }
}

impl QuantityFixture for Ledger {
    fn quantity(&self) -> &dyn IntentQuantity {
        self
    }
    fn case(&self) -> &QuantityCase {
        &self.case
    }
}

/// One wrong behaviour and the row that must catch it.
struct Wrong(&'static str, Fault, RuleId);

macro_rules! mutant_of {
    ($fixture:ty) => {
        impl Mutant<$fixture> for Wrong {
            fn id(&self) -> MutantId {
                MutantId::new(self.0)
            }
            fn must_fail(&self) -> Vec<RuleId> {
                vec![self.2]
            }
            fn apply(&self, fixture: &mut $fixture) -> Applied {
                fixture.fault = self.1;
                Applied::Yes
            }
        }
    };
}
mutant_of!(Source);
mutant_of!(Ledger);

#[tokio::test]
async fn the_fake_source_conforms_and_every_row_can_fail() {
    let report = run(&SourceSuite, &mut Source::new(true), &Options::default()).await;
    assert!(report.is_conformant(), "{report:?}");
    assert!(report.skipped.is_empty(), "{report:?}");

    // A read-only provider: the writing rows are listed as skipped, never passed.
    let partial = Options {
        partial: true,
        ..Options::default()
    };
    let report = run(&SourceSuite, &mut Source::new(false), &partial).await;
    assert!(report.is_conformant(), "{report:?}");
    assert_eq!(report.skipped.len(), 5, "{report:?}");

    let wrong = [
        Wrong("forgets-capability", Fault::ForgetsCapability, s::NAMED),
        Wrong("reads-nothing", Fault::ReadsNothing, s::READS),
        Wrong("shows-hidden", Fault::ShowsHidden, s::HIDDEN),
        Wrong("lists-hidden", Fault::ListsHidden, s::SEARCH_HIDES),
        Wrong("ignores-purpose", Fault::IgnoresPurpose, s::NARROWS),
        Wrong("ignores-limit", Fault::IgnoresLimit, s::LIMIT),
        Wrong("new-is-open", Fault::NewIsOpen, s::NEW_DRAFT),
        Wrong("foreign-allowed", Fault::ForeignAllowed, s::FOREIGN),
        Wrong("ignores-revision", Fault::IgnoresRevision, s::STALE),
        Wrong(
            "ignores-state-revision",
            Fault::IgnoresStateRevision,
            s::STALE_STATE,
        ),
        Wrong("keeps-deleted", Fault::KeepsDeleted, s::DELETE),
        Wrong(
            "writes-although-off",
            Fault::WritesAlthoughOff,
            s::UNSUPPORTED,
        ),
    ];
    // The last mutant needs a read-only fake, the others a writing one.
    let mut mutants: Vec<Box<dyn Mutant<Source>>> = Vec::new();
    for w in wrong {
        mutants.push(Box::new(w));
    }
    let off = mutants.pop().unwrap();
    let proof = prove(
        &SourceSuite,
        &|| Box::new(Source::new(true)),
        &mutants,
        &Options::default(),
    )
    .await;
    assert_eq!(proof.caught.len(), mutants.len(), "{proof:?}");
    assert_eq!(
        proof.failures.len(),
        1,
        "only `unsupported` is left: {proof:?}"
    );

    let mut read_only = Source::new(false);
    off.apply(&mut read_only);
    let report = run(&SourceSuite, &mut read_only, &partial).await;
    assert!(report.failed(s::UNSUPPORTED), "{report:?}");
}

#[tokio::test]
async fn the_fake_ledger_conforms_and_every_row_can_fail() {
    let report = run(&QuantitySuite, &mut Ledger::new(), &Options::default()).await;
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );

    let wrong = [
        Wrong("invents-bookings", Fault::InventsBookings, q::UNBOOKED),
        Wrong("forgets-bookings", Fault::ForgetsBookings, q::BOOKS),
        Wrong("counts-twice", Fault::CountsTwice, q::IDEMPOTENT),
        Wrong("overwrites-key", Fault::OverwritesKey, q::MISMATCH),
        Wrong("no-limit", Fault::NoLimit, q::TOO_MUCH),
        Wrong("limit-per-key", Fault::LimitPerKey, q::SUM),
        Wrong("keeps-released", Fault::KeepsReleased, q::RELEASE),
        Wrong("books-closed", Fault::BooksClosed, q::CLOSED),
    ];
    let mutants: Vec<Box<dyn Mutant<Ledger>>> = wrong
        .into_iter()
        .map(|w| Box::new(w) as Box<dyn Mutant<Ledger>>)
        .collect();
    let proof = prove(
        &QuantitySuite,
        &|| Box::new(Ledger::new()),
        &mutants,
        &Options::default(),
    )
    .await;
    assert!(proof.is_proven(), "{proof:?}");
}
