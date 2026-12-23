//! How urgent a notification is and how long it stays.
//!
//! Pattern: Value objects (closed sets of the freedesktop, portal, Android and WHATWG common core; the rule that turns them into
//! a lifetime is the facade's policy, not here).

/// How urgent (freedesktop urgency 0 to 2; the portal's `urgent` is `Critical`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Urgency {
    /// Can wait; never takes the screen.
    Low,
    /// The usual.
    #[default]
    Normal,
    /// Stays until it is closed (no expiry unless one is set); asks for the person.
    Critical,
}

impl Urgency {
    /// The name in a command (`low`, `normal`, `critical`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::Critical => "critical",
        }
    }

    /// From the name in a command, or the portal's `urgent`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "low" => Some(Self::Low),
            "normal" => Some(Self::Normal),
            "critical" | "urgent" => Some(Self::Critical),
            _ => None,
        }
    }
}

/// How long it stays.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Expire {
    /// By urgency: `Low` and `Normal` for the time of the policy, `Critical` until it is closed (ADR 0065: success goes by
    /// itself, a failure stays). A question always stays until it is answered, and so does a notification of the category `error`:
    /// a failure stays until it is closed, whatever urgency it was told with (ADR 0065 point 5).
    #[default]
    Default,
    /// Until it is closed.
    Never,
    /// This many milliseconds.
    After(u64),
}
