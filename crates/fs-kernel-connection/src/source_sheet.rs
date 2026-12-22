//! The limits and hosts of one source entry.
//!
//! Pattern: Value Object - data an implementation reads; the floors are in the types and in `check`.

use std::time::Duration;

use crate::{AddressRule, ByteCap, FetchRefusal, HostList, LeaseRef, TimeCap};

/// Pattern: Value Object (data) - what a source entry says about itself: its `hosts` allow-list, the `size_cap` and `time_cap`
/// of an answer, the shortest time an answer is kept (`expires_min`), and a credential it must NOT have. The data may be stricter
/// than the floors, never weaker: https only, caps present, no credential (M-b, M-d, M-e) are in code.
#[derive(Clone, Debug)]
pub struct SourceSheet {
    hosts: HostList,
    size_cap: ByteCap,
    time_cap: TimeCap,
    expires_min: Duration,
    credential: Option<LeaseRef>,
}

impl SourceSheet {
    /// A sheet without a credential.
    #[must_use]
    pub fn new(
        hosts: HostList,
        size_cap: ByteCap,
        time_cap: TimeCap,
        expires_min: Duration,
    ) -> Self {
        Self {
            hosts,
            size_cap,
            time_cap,
            expires_min,
            credential: None,
        }
    }

    /// The same sheet naming a credential (which makes [`SourceSheet::check`] refuse it).
    #[must_use]
    pub fn with_credential(mut self, lease: LeaseRef) -> Self {
        self.credential = Some(lease);
        self
    }

    /// The floors of the sheet itself.
    ///
    /// # Errors
    /// [`FetchRefusal::NoCredentialAllowed`] when the sheet names a credential.
    pub fn check(&self) -> Result<(), FetchRefusal> {
        match self.credential {
            Some(_) => Err(FetchRefusal::NoCredentialAllowed),
            None => Ok(()),
        }
    }

    /// The address rule of this entry: https only, only its hosts.
    #[must_use]
    pub fn rule(&self) -> AddressRule {
        AddressRule::source(self.hosts.clone())
    }

    /// The size cap: the stricter of the sheet and the caller's.
    #[must_use]
    pub fn size_cap_under(&self, asked: ByteCap) -> ByteCap {
        self.size_cap.min(asked)
    }

    /// The time cap: the stricter of the sheet and the caller's.
    #[must_use]
    pub fn time_cap_under(&self, asked: TimeCap) -> TimeCap {
        self.time_cap.min(asked)
    }

    /// The shortest time an answer is kept, even when the source says less.
    #[must_use]
    pub fn expires_min(&self) -> Duration {
        self.expires_min
    }
}
