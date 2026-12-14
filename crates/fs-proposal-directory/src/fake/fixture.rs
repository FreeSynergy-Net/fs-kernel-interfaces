//! The fake is its own conformance fixture.
//!
//! Pattern: Adapter (the fake adapts itself to the fixture of the rules).

use super::FakeProposals;
use crate::conformance::ConformanceFixture;
use crate::proposals_v1::{IntentQuantity, ProposalSource};

impl ConformanceFixture for FakeProposals {
    fn source(&self) -> Box<dyn ProposalSource> {
        Box::new(self.clone())
    }

    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        Some(Box::new(self.clone()))
    }
}
