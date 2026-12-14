//! Mutants of the fake: a provider with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (a provider around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
#[path = "mutants/mutant.rs"]
mod mutant;

use fs_kernel_proposal_directory::conformance::run_conformance;
use mutant::{Fault, Mutant};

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
