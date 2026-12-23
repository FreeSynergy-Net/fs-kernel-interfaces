//! The explicit "not possible" answer of a part (ADR 0045).
//!
//! Pattern: Null Object - returned by default methods instead of a silent no-op. Moved from `fs-kernel-interfaces`
//! (`Unsupported`) so this crate is a leaf; the wire form (`write`/`read`) stays at the module edge of the interfaces crate.

use std::fmt;

/// The explicit answer "not possible": the part looked for a way and there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported {
    capability: String,
    reason: String,
}

impl Unsupported {
    /// "Not possible" for `capability` (an id like `package.update`), with the reason.
    pub fn new(capability: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            capability: capability.into(),
            reason: reason.into(),
        }
    }

    /// Capability id that is not possible.
    #[must_use]
    pub fn capability(&self) -> &str {
        &self.capability
    }

    /// Why it is not possible (and what was tried).
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not possible: {} ({})", self.capability, self.reason)
    }
}

impl std::error::Error for Unsupported {}
