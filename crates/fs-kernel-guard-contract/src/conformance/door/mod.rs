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
//! refuse; 11 vanished guards refuse; 12 the tree is bounded; 13 two guards: refuse wins; 14 a mark read error refuses; 15 the mark is read fresh at every call; 16 a person and a seat never match each other; 17 two spellings of one person are one actor; 18 the stored form round-trips; 19 a pass is refused for the other variant; 20 an unknown or bad stored actor refuses; 21 facts written outside the door give a pass that only holds for what it names; 22 the floor refuses an AI seat that is not released and lets every other seat kind through; 23 an allow-list matches a seat by name only, whatever its kind; 24 a seat of an unknown kind is never made, a kind that extends `ai` is an AI; 25 a stored guard names seats without a kind; 26 the writer of the mark: birth once, raise forward with compare and set, conflict and not-forward leave the mark; 27 the decision that calls the writer is given to a human person in person only.
//! Every row runs through both shells of the evaluator (sync and async) with the same expectations.

mod drive;
mod fake_kinds;
mod fake_writer;
mod fakes;
mod fakes_actor;
mod helpers;
mod rows_actor;
mod rows_facts;
mod rows_mark;
mod rows_refuse;
mod rows_seat;
mod rows_step;
mod rows_tree;
mod rows_writer;
mod run;

pub use fake_kinds::FakeKindDirectory;
pub use fake_writer::FakeMarkWriter;
pub use fakes::{Failing, FakeFacts, FakeFloor, FakeMarkSource, FakeRegistry};

pub use run::run_door_conformance;
