//! The clock hook of a fixture.
//!
//! Pattern: Template Method (default: cannot).

use crate::Supported;
use async_trait::async_trait;
use std::time::Duration;

/// Pattern: Template Method - A fixture that can move the clock of the provider under test and run its timers.
#[async_trait]
pub trait FixtureClock: Send + Sync {
    /// Let `by` pass at the provider and run its timers. `Duration::ZERO` only asks whether it can.
    async fn advance(&self, _by: Duration) -> Supported {
        Supported::Unsupported
    }
}
