//! Runs every row of the door through both shells of the evaluator.
//!
//! Pattern: Template Method (a fixed list of rows run once per shell).

use super::drive::{AsyncDrive, Checks, Drive, SyncDrive};
use super::{
    rows_actor, rows_facts, rows_mark, rows_refuse, rows_seat, rows_step, rows_tree, rows_writer,
};
use crate::conformance::Report;

/// Run ALL rows of the door and report them. Every row runs TWICE with the same expectations, once through the synchronous
/// evaluator (`sync: `) and once through the asynchronous one (`async: `, over the ready adapters), so the two shells must give
/// the same answer in every scenario.
#[must_use]
pub fn run_door_conformance() -> Report {
    let mut report = Report::default();
    let drives: [&dyn Drive; 2] = [&SyncDrive, &AsyncDrive];
    for drive in drives {
        let mut checks = Checks::new(&mut report, drive.prefix());
        rows_tree::run(&mut checks, drive);
        rows_step::run(&mut checks, drive);
        rows_refuse::run(&mut checks, drive);
        rows_mark::run(&mut checks, drive);
        rows_actor::run(&mut checks, drive);
        rows_facts::run(&mut checks, drive);
        rows_seat::run(&mut checks, drive);
        rows_writer::run(&mut checks);
    }
    report
}
