//! A source's no, with the earliest time to ask again.
//!
//! Pattern: Value Object - the typed refusal of the standard.

use fs_kernel_types::Utc;

use crate::SourceRefusal;

/// Pattern: Value Object - the reason ([`SourceRefusal`]) and, when the source named one, the instant before which asking again
/// is useless or against its terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    reason: SourceRefusal,
    retry_after: Option<Utc>,
}

impl Refused {
    /// A refusal for `reason`, with no time to ask again.
    #[must_use]
    pub fn because(reason: SourceRefusal) -> Self {
        Self {
            reason,
            retry_after: None,
        }
    }

    /// The same refusal with the earliest time to ask again.
    #[must_use]
    pub fn retry_after(mut self, instant: Utc) -> Self {
        self.retry_after = Some(instant);
        self
    }

    /// Why.
    #[must_use]
    pub fn reason(&self) -> SourceRefusal {
        self.reason
    }

    /// The earliest time to ask again, if the source said.
    #[must_use]
    pub fn earliest_retry(&self) -> Option<Utc> {
        self.retry_after
    }
}
