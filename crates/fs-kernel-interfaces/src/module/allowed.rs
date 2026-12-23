//! The yes of the rights rules.
//!
//! Pattern: Value Object - the answer "this may be done" is an object, not a bare `true`.

/// Pattern: Value Object - the yes of a [`RightsRules`](super::RightsRules): this asker may run this command on this record at
/// this time. It carries nothing else: a yes is not a right to anything beyond the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Allowed;

impl Allowed {
    /// The yes.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Default for Allowed {
    fn default() -> Self {
        Self::new()
    }
}
