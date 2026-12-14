//! What a provider under test offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, a provider adapts itself to it). Who asks is the shared
//! `FixtureSeat`; `quantity` has a default that says "cannot": the rules that need it are SKIPPED, never passed.

use crate::proposals_v1::{IntentQuantity, PersonRef, ProposalSource};
use fs_kernel_fixture_kit::FixtureSeat;

/// Pattern: Adapter - The provider under test. One home; the seat says who asks from now on.
pub trait ConformanceFixture: FixtureSeat<PersonRef> + Send + Sync {
    /// The source of the home, asked by whoever sits now.
    fn source(&self) -> Box<dyn ProposalSource>;

    /// The capability object of the bookings of this home; `None` = the rules of the bookings are skipped.
    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        None
    }
}
