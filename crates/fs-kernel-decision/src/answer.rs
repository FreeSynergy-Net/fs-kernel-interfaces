//! The three answers of a condition.
//!
//! Pattern: Value Object with Kleene logic - a closed set of three, and the logic over it stands ONLY here. It lives in
//! this leaf because [`Ruling::answer`](crate::Ruling::answer) projects onto it; `fs_kernel_interfaces::object::Answer` is this type.

/// The three answers. The logic over them stands ONLY here (`and`, `or`, `not`).
///
/// A closed set: a fourth answer would be another logic, so a `match` over it stays complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Fulfilled.
    Yes,
    /// Not fulfilled.
    No,
    /// Not decided yet.
    Open,
}

impl Answer {
    /// Kleene AND.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Yes, Self::Yes) => Self::Yes,
            _ => Self::Open,
        }
    }

    /// Kleene OR.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        self.not().and(other.not()).not()
    }

    /// Kleene NOT: `Open` stays `Open`.
    #[must_use]
    #[allow(clippy::should_implement_trait)] // three-valued: `std::ops::Not` would suggest a boolean
    pub fn not(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::No => Self::Yes,
            Self::Open => Self::Open,
        }
    }
}
