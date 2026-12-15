//! Whether the AI may act at all.
//!
//! Pattern: State (a closed set of two, matched in this one file). Fail shut: unset and unknown read as Stopped.

/// Pattern: State - the guard is open (releases count) or stopped (nothing is allowed, nothing is asked).
///
/// The default is [`Stopped`](Self::Stopped): a state nobody wrote, or could not be read, is a stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GuardMode {
    /// Releases count.
    Open,
    /// The emergency stop: every call is refused, even a released one.
    #[default]
    Stopped,
}

impl GuardMode {
    /// True when this mode lets releases count.
    #[must_use]
    pub fn lets_releases_count(self) -> bool {
        match self {
            Self::Open => true,
            Self::Stopped => false,
        }
    }
}
