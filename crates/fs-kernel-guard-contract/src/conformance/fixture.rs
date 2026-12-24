//! What a gate under test offers to the rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an implementor adapts itself to it).

pub use fs_kernel_fixture_kit::Report;

use crate::{Gate, GuardMode, Release};

/// Pattern: Adapter - a way to get a gate in a given state. The state (mode and releases) is module state; the kit hands it
/// in as values and judges only the answers.
pub trait GateFixture: Send + Sync {
    /// A gate whose state is `mode` and `releases`.
    fn gate(&self, mode: GuardMode, releases: &[Release]) -> Box<dyn Gate>;

    /// A gate whose state could not be read. It must answer like a stopped guard (never yes). `None`: the rule is skipped.
    fn unreadable(&self) -> Option<Box<dyn Gate>> {
        None
    }
}
