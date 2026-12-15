//! Whether the person is active.
//!
//! Pattern: Strategy - one source per OS (Wayland idle notify, Windows last input). The answer `Unavailable` is an answer:
//! a source that cannot read says so and never guesses (RB-1, defined here once, contract D6).

use fs_kernel_interfaces::Unsupported;

/// Pattern: Value Object - what a source says about the person right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Activity {
    /// The person is using the machine.
    Active,
    /// The person is not.
    Idle,
    /// The source cannot tell (no permission, no protocol): never a guess.
    Unavailable(Unsupported),
}

/// Pattern: Strategy - one way to read whether the person is active or idle. Active and idle only; what the person is doing
/// is nobody's business.
pub trait ActivitySource: Send + Sync {
    /// The answer now.
    fn now(&self) -> Activity;
}
