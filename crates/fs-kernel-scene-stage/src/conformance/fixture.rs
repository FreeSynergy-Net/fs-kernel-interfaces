//! What an engine under test offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an engine adapter adapts itself to it). `cause` has a default that says
//! "cannot": the rules that need it are SKIPPED, never passed.

use crate::{Signal, Stage};
use fs_kernel_fixture_kit::Supported;

/// Pattern: Adapter - The engine under test.
pub trait ConformanceFixture {
    /// A new, empty stage (nothing shown, no signal waiting).
    fn stage(&self) -> Box<dyn Stage>;

    /// Make `stage` (made by [`ConformanceFixture::stage`]) report `signal` at its next `signals` call, behind the ones caused
    /// before. `Unsupported` = cannot; the rules of the signals are skipped.
    fn cause(&self, _stage: &mut dyn Stage, _signal: &Signal) -> Supported {
        Supported::Unsupported
    }
}
