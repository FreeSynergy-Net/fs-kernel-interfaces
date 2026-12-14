//! The conformance kits of the board ports against the fakes (and against sources that carry nothing).
//!
//! Pattern: none (tests). Red when a fake breaks a rule, or when the kits stop noticing.
mod board_common;

use board_common::{CardsFx, ColumnsFx, now};
use fs_kernel_interfaces::board::conformance::{run_cards, run_columns};
use fs_kernel_interfaces::board::fake::{FakeCards, FakeColumns};

#[test]
fn the_fake_card_source_passes_every_rule() {
    let report = now(run_cards(&CardsFx::new(FakeCards::new(
        "Task",
        board_common::rows(),
    ))));
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 12,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.is_complete());
}

#[test]
fn the_fake_column_source_passes_every_rule() {
    let report = now(run_columns(&ColumnsFx::new(FakeColumns)));
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 14,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.is_complete());
}

#[test]
fn a_card_source_without_cards_fails() {
    let report = now(run_cards(&CardsFx::new(FakeCards::new("Task", Vec::new()))));
    assert!(!report.failures().is_empty() && !report.is_complete());
}

#[test]
fn an_empty_report_is_not_complete() {
    assert!(!fs_kernel_interfaces::board::conformance::Report::default().is_complete());
}
