//! One command of a module as an object.
//!
//! Pattern: Command (handler) in a Registry, "Replace Conditional with Polymorphism" - the body of `ModuleCore::apply` is a lookup,
//! not a `match` over the command key. A new command is a new object plus one `register`. Deviation: generic over the state `S` the
//! module hands in (its unit of work over the store); a handler holds no store handle of its own, so ONE command stays ONE
//! transaction and one undo unit (`fs-objects` `write_by`) however many objects it touches.

use crate::module::Applied;

use super::{Keyed, Registry, Reply, Stamped};

/// Pattern: Command (handler) - runs ONE command key ([`Keyed::key`] = the contract key, `person.update`).
/// It never checks rights (the wrapper asked the rules before) and never reads a sender from the arguments.
///
/// Local on purpose (no `Send + Sync`): it answers with the local [`Reply`] in the module's `LocalSet`.
pub trait Handler<S: ?Sized>: Keyed {
    /// Run the command on `state`.
    fn run<'a>(&'a self, state: &'a S, sent: &'a Stamped) -> Reply<'a, Applied>;
}

/// The commands of one module, by key. Generic handlers (create, update, delete of any kind) register here like the special ones.
pub type Handlers<S> = Registry<dyn Handler<S>>;
