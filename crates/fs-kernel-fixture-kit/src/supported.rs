//! The answer of a fixture hook: done, not offered, or tried and failed.
//!
//! Pattern: Value Object (three closed states; a failed move is a failure of the rule, never a quiet skip).

/// The answer of a fixture hook. Never dropped: a failed move is a failure of the rule.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Supported {
    /// The hook ran and ended without error.
    Done,
    /// The fixture cannot do this; the rules that need it are reported as skipped.
    Unsupported,
    /// The fixture tried and it failed: the reason.
    Failed(String),
}

impl Supported {
    /// Whether the hook ran.
    #[must_use]
    pub fn is_done(&self) -> bool {
        matches!(self, Self::Done)
    }
}

impl From<bool> for Supported {
    /// `true` = done, `false` = not offered.
    fn from(done: bool) -> Self {
        if done { Self::Done } else { Self::Unsupported }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FixtureClock, FixtureSeat};
    use std::time::Duration;

    struct Bare;
    impl FixtureClock for Bare {}
    impl FixtureSeat<str> for Bare {}

    #[tokio::test]
    async fn defaults_say_cannot() {
        assert_eq!(Bare.advance(Duration::ZERO).await, Supported::Unsupported);
        assert_eq!(Bare.act_as("x").await, Supported::Unsupported);
        assert!(Supported::from(true).is_done());
        assert!(!Supported::from(false).is_done());
    }
}
