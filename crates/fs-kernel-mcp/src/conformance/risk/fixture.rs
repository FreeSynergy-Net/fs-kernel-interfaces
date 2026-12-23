//! What an implementor of `RiskSource` offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an implementor adapts itself to it). The hook after the first two has
//! a default that says "cannot": the rules that need it are SKIPPED, never passed.
//!
//! The contract has no clock and no seat: marks are data that a source holds, so the fixture extends neither hook of
//! `fs-kernel-fixture-kit`.

use crate::RiskSource;

/// Pattern: Adapter - The risk source under test.
pub trait ConformanceFixture: Send + Sync {
    /// A source that holds marks: at least one target marked `read`, `add` or `change` (a low class) makes the rules of
    /// the near misses count; targets of every other class are welcome. Every call returns a source of the same content.
    fn marked(&self) -> Box<dyn RiskSource>;

    /// A source that holds nothing at all: no mark, no release, no format.
    fn empty(&self) -> Box<dyn RiskSource>;

    /// A source that cannot answer (its files cannot be read, its store is down) but can still be asked. `None`: the
    /// rule is skipped.
    fn cannot_answer(&self) -> Option<Box<dyn RiskSource>> {
        None
    }
}
