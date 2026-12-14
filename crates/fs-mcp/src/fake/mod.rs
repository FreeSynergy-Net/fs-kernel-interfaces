//! Fakes that pass the conformance kits, for tests of the callers and as the reference of each kit.
//!
//! Pattern: Fake (test double) behind the traits `Grants`, `Calls` and `RiskSource`. Each fake is its own conformance fixture.

#[cfg(feature = "generated")]
mod calls;
#[cfg(feature = "generated")]
mod grants;
mod risk;

#[cfg(feature = "generated")]
pub use calls::{FAKE_TOOLS, FakeCalls, FakeCallsFixture};
#[cfg(feature = "generated")]
pub use grants::{FakeGrants, FakeGrantsFixture};
pub use risk::{FakeRisk, FakeRiskFixture};
