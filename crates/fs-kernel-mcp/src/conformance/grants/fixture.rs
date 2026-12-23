//! What an implementor of `Grants` offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an implementor adapts itself to it). Every hook after the first
//! has a default that says "cannot": the rules that need it are SKIPPED, never passed.
//!
//! The contract has no clock and no seat: a grant is asked about a recipient that is passed in, and a revocation is a
//! move on the object under test, so the fixture extends neither hook of `fs-kernel-fixture-kit`.

use fs_kernel_fixture_kit::Supported;

use crate::serve::{Grants, PlacePath, Recipient, ToolName};

/// A set of grants that holds exactly one grant, and the move that takes it back.
pub struct Revocable {
    /// The grants, holding exactly the one grant that was asked for.
    pub grants: Box<dyn Grants>,
    /// Take the grant back. It must stop counting at the next question (no cache, a revocation works at once).
    pub revoke: Box<dyn Fn() -> Supported>,
}

/// Pattern: Adapter - The grants under test.
pub trait ConformanceFixture: Send + Sync {
    /// A set of grants that holds nothing: nobody is released. Every call returns a NEW, empty set.
    fn nobody(&self) -> Box<dyn Grants>;

    /// A set that holds exactly ONE grant: `who` may see the place `path` of the result of the tool `tool`, and nothing
    /// else. `None`: the fixture cannot make a grant (a set that never grants anything, like `DenyAll`); the rules that
    /// need a grant are skipped.
    fn granting(
        &self,
        _who: &Recipient,
        _tool: &ToolName,
        _path: &PlacePath,
    ) -> Option<Box<dyn Grants>> {
        None
    }

    /// Like [`Self::granting`], with the move that revokes the grant. `None`: the rules of a revocation are skipped.
    fn revocable(
        &self,
        _who: &Recipient,
        _tool: &ToolName,
        _path: &PlacePath,
    ) -> Option<Revocable> {
        None
    }
}
