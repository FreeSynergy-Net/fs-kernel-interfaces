//! The two kits run over a fake provider, and every row is proven to fail on a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants).
mod common;
#[path = "fakes/ledger.rs"]
mod ledger;
#[path = "fakes/source.rs"]
mod source;

use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove, run};
use fs_proposal_directory::conformance::{
    QuantitySuite, SourceSuite, quantity_rows as q, source_rows as s,
};
use ledger::Ledger;
use source::Source;

/// What a wrong provider does wrong: one per mutant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fault {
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
