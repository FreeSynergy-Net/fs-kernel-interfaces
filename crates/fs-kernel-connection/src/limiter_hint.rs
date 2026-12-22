//! What the limiter said before the call.
//!
//! Pattern: Value Object - the answer of the shared limiter, handed in with the control.

use fs_kernel_types::Utc;

/// Pattern: Value Object - the limiter's decision for this call: `Admit`, or `NotYet` with the instant the key may be used again.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimiterHint {
    /// The call may go.
    Admit,
    /// Not before `until`.
    NotYet {
        /// The instant the call may be made.
        until: Utc,
    },
}
