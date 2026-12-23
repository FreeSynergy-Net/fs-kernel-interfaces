//! The seat hook of a fixture: who asks.
//!
//! Pattern: Template Method (default: cannot).

use crate::Supported;
use async_trait::async_trait;

/// Pattern: Template Method - A fixture that can change who asks from now on; `Who` is how the contract names the asker.
#[async_trait]
pub trait FixtureSeat<Who: Sync + ?Sized>: Send + Sync {
    /// Say who asks from now on.
    async fn act_as(&self, _who: &Who) -> Supported {
        Supported::Unsupported
    }
}
