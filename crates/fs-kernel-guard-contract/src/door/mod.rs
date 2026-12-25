//! The guard of the door: a filter in security mode, its registry and the step that passes or refuses.
//!
//! * [`Guard`] - its OWN sealed type (no extension): a [`GuardTree`] of positive bases ([`PositiveRef`]) joined by AND, OR and
//!   "at least k of n". There is NO NOT, XOR, NAND, NOR, implication or deny-list: they cannot be written, and the stored form
//!   ([`StoredTree`], which can hold them) is refused whole at load ([`Guard::from_stored`]). [`Guard::new`] is the one validator.
//! * Three values: a guard answers [`Answer`](fs_kernel_decision::Answer); at the top only `Yes` passes, `No` and `Open` refuse.
//! * [`GuardRegistry`] (and [`GuardRegistryAsync`]) - the bound guards at ONE revision, with [`HighWaterMark`] against vanished
//!   guards; every error, unknown kind, panic and timeout is a refusal.
//! * [`Evaluator`] - the pure step: the compiled [`ActorsFloor`] and every bound guard at capability, kind and object level are
//!   AND-ed (refuse wins). It gives a [`Passed`], bound to target, revision and actor, used once by the acting step.
//!
//! This module is NEW beside the old AI-release types of the crate root, whose `Refused` has the same name; they move out to
//! `fs-operators-guard-actors` later, then `door` is flattened into the root (card). Use `fs_kernel_guard_contract::door::Refused`.
//!
//! Pattern: Specification (the guard) + Repository (the registry) + Template Method (the step). Deviation: the guard is a closed
//! type, not a flag on a filter, so data cannot switch security mode off.

mod actor;
mod base;
mod bounds;
mod digest;
mod evaluate;
mod facts;
mod floor;
mod guard;
mod human_decision;
mod listed;
mod mark;
mod mark_source;
mod mark_writer;
mod names;
mod operator_ref;
mod passed;
mod problem;
mod refusal;
mod registry;
mod seat;
mod target;
mod tree;

pub use actor::{ActorId, PersonActor, StoredActor};
pub use base::PositiveRef;
pub use bounds::{DEFAULT_MAX_DEPTH, DEFAULT_MAX_LISTED, DEFAULT_MAX_NODES, GuardBounds};
pub use digest::guard_set_digest;
pub use evaluate::Evaluator;
pub use facts::{ActorFacts, FactsFailure};
pub use floor::ActorsFloor;
pub use guard::Guard;
pub use human_decision::HumanDecision;
pub use listed::ListedActor;
pub use mark::HighWaterMark;
pub use mark_source::{MarkReadError, MarkReading, MarkSource, MarkSourceAsync, ReadyMarkSource};
pub use mark_writer::{MarkWriteError, MarkWriter};
pub use names::{GroupName, InstanceName};
pub use operator_ref::OperatorRef;
pub use passed::Passed;
pub use problem::{Connective, GuardProblem};
pub use refusal::{Differed, RefusalCode, Refused};
pub use registry::{
    BindingLevel, GuardBody, GuardFamily, GuardRef, GuardRegistry, GuardRegistryAsync, Reading,
    ReadyRegistry, RegistryError,
};
pub use seat::SeatKind;
pub use target::Target;
pub use tree::{GuardTree, StoredBase, StoredTree};
