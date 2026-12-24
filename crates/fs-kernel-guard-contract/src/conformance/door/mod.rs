//! The rows of the door: the guard type, the registry and the step, run against in-memory fakes.
//!
//! Pattern: Template Method (a fixed list of rows) over the fakes of this module. The rows check the types and the step of this
//! crate; a registry of a module (`fs-module-workflow`) runs the same step rows against its own registry later (card).
//!
//! The rows, by number: 1 a NOT cannot be written and a stored NOT is refused at load; 2 a stored guard edited to contain a NOT
//! refuses its target; 3 XOR, NAND, NOR, implication and deny-lists are refused; 4 k = 0 and k > n are refused, `2 of {...}` and
//! `Human AND Active member of X` are accepted; 5 an empty allow-list is refused; 6 an empty registry plus an unreleased AI is
//! refused (the floor); 7 a pass is bound to its revision; 8 one snapshot per step, a revoked member does not pass on the next
//! revision; 9 every failure refuses (unreadable, unknown kind, panic, timeout); 10 an object-level pass does not lift a kind-level
//! refuse; 11 vanished guards refuse; 12 the tree is bounded; 13 two guards: refuse wins; 14 a mark read error refuses; 15 the mark is read fresh at every call; 16 a person and a seat never match each other; 17 two spellings of one person are one actor; 18 the stored form round-trips; 19 a pass is refused for the other variant; 20 an unknown or bad stored actor refuses; 21 facts written outside the door give a pass that only holds for what it names.
//! Every row runs through both shells of the evaluator (sync and async) with the same expectations.

mod drive;
mod fakes;
mod helpers;
mod rows_actor;
mod rows_facts;
mod rows_mark;
mod rows_step;
mod rows_tree;

pub use fakes::{Failing, FakeFacts, FakeFloor, FakeMarkSource, FakeRegistry};

use drive::{AsyncDrive, Checks, Drive, SyncDrive};

use super::Report;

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
        rows_mark::run(&mut checks, drive);
        rows_actor::run(&mut checks, drive);
        rows_facts::run(&mut checks, drive);
    }
    report
}
