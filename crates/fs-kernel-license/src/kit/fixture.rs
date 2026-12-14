//! What an implementor hands the kit.
//!
//! Pattern: Strategy - each implementor supplies its table and a context behind one trait; the rows know no table.

use crate::{KnownPolicies, UseContext};

/// Pattern: Strategy - the table of known licenses to test (LC-2's data, or a test's rows) and the context to ask in.
pub trait Fixture {
    /// The table under test.
    fn table(&self) -> &dyn KnownPolicies;

    /// The context the asks are made in: an actor, and any time the table's rows need.
    fn context(&self) -> &UseContext;
}
