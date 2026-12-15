//! The handle of a running watch.
//!
//! Pattern: Resource Acquisition Is Initialization - the watch stops when the handle is dropped.

use std::any::Any;
use std::fmt;

/// Pattern: RAII handle - the watch of a feed; dropping it stops the watch.
pub struct Watching {
    _guard: Box<dyn Any + Send + Sync>,
}

impl Watching {
    /// A watch held by `guard`; the guard's `Drop` stops it.
    #[must_use]
    pub fn new(guard: Box<dyn Any + Send + Sync>) -> Self {
        Self { _guard: guard }
    }
}

impl fmt::Debug for Watching {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Watching")
    }
}
