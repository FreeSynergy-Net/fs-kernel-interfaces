//! Mutants: each fault of the fake must turn at least the named row red.
//!
//! Pattern: Mutation test (a rule that no fault can turn red proves nothing).

mod common;

use fs_kernel_llm::conformance::{FakeFixture, Fault, GateFault, run_transport_conformance};

fn failed_rows(fixture: FakeFixture) -> String {
    let report = common::block_on(run_transport_conformance(&fixture));
    report
        .failures()
        .iter()
        .map(|f| f.rule().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_transport_fault_is_caught_by_its_row() {
    let cases = [
        (Fault::TextOutOfOrder, "row 1:"),
        (Fault::TwoStops, "row 1:"),
        (Fault::SilentClose, "row 1b:"),
        (Fault::RetriesSpendCap, "row 1c:"),
        (Fault::KeepsSending, "row 2:"),
        (Fault::DeliversAhead, "row 2:"),
        (Fault::WrongMark, "row 3:"),
        (Fault::SkipsMeter, "row 5:"),
        (Fault::SkipsMeter, "row 15:"),
        (Fault::SkipsMeter, "row 16:"),
        (Fault::SkipsMeter, "row 17:"),
        (Fault::EstimatesUsage, "row 7:"),
        (Fault::ClaimsCacheExcluded, "row 12:"),
        (Fault::ForwardsInvalid, "row 8c:"),
        (Fault::ToolUseDespiteRefusal, "row 2a:"),
        (Fault::LeaksKey, "row 6:"),
        (Fault::SendsUnfilteredResults, "row 9:"),
        (Fault::ForwardsAllThinking, "row 13:"),
        (Fault::OverwritesCollision, "row 14:"),
        (Fault::IgnoresReportedUsage, "row 11:"),
        (Fault::FabricatesZeroUsage, "row 12b:"),
        (Fault::RunsPricedWithoutCap, "row 18:"),
        (Fault::RefusesUnpricedWithoutCap, "row 19:"),
        (Fault::RefusesPricedUnderCap, "row 20:"),
        (Fault::ChecksTopKindOnly, "row 21:"),
        (Fault::ChecksTopKindOnly, "row 22:"),
        (Fault::ChecksTopKindOnly, "row 23:"),
        (Fault::RunsHalfPricedCache, "row 24:"),
        (Fault::RefusesUnpricedLocalUnderCap, "row 25:"),
        (Fault::RunsUnpricedRemoteWithoutCap, "row 26:"),
        (Fault::RunsUnpricedRemoteUnderCap, "row 27:"),
    ];
    for (fault, row) in cases {
        let failed = failed_rows(FakeFixture::with_fault(fault));
        assert!(
            failed.contains(row),
            "{fault:?} was not caught by {row}; failed rows:\n{failed}"
        );
    }
}

#[test]
fn every_gate_fault_is_caught_by_its_row() {
    let cases = [
        (GateFault::IgnoresProfile, "row 4:"),
        (GateFault::ExecutesProposal, "row 4:"),
        (GateFault::SkipsActorRights, "row 4a:"),
        (GateFault::SkipsPersonAllow, "row 4a:"),
        (GateFault::NoAudit, "row 4a:"),
        (GateFault::AuditWrongActor, "row 4a:"),
        (GateFault::ArgsAfterRules, "row 10:"),
        (GateFault::ReordersResults, "row 8:"),
    ];
    for (fault, row) in cases {
        let failed = failed_rows(FakeFixture::with_gate_fault(fault));
        assert!(
            failed.contains(row),
            "{fault:?} was not caught by {row}; failed rows:\n{failed}"
        );
    }
}
