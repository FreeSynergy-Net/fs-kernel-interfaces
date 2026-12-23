//! How long a consent proof lives.
//!
//! Pattern: Value Object + Policy - the profile says how long (data, key `consent.proof-lifetime`), the code only holds the
//! default and a hard cap.

use fs_kernel_types::Utc;

/// The default lifetime when the profile says nothing: ten minutes.
pub const CONSENT_LIFETIME_DEFAULT_MINUTES: u32 = 10;
/// The hard cap: no profile makes a proof live longer than 24 hours.
pub const CONSENT_LIFETIME_CAP_MINUTES: u32 = 24 * 60;

const MILLIS_PER_MINUTE: i64 = 60_000;

/// Pattern: Value Object - the lifetime of one proof: the profile value (key `consent.proof-lifetime`, in minutes) and the
/// instant the run is alive until. `0` minutes means a proof that is already expired when issued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsentLifetime {
    minutes: u32,
    run_alive_until: Option<Utc>,
}

impl ConsentLifetime {
    /// From the profile value (`None`: the default of ten minutes) and the end of the run (`None`: not known to end).
    #[must_use]
    pub fn new(profile_minutes: Option<u32>, run_alive_until: Option<Utc>) -> Self {
        Self {
            minutes: profile_minutes
                .unwrap_or(CONSENT_LIFETIME_DEFAULT_MINUTES)
                .min(CONSENT_LIFETIME_CAP_MINUTES),
            run_alive_until,
        }
    }

    /// The minutes in force, after the default and the cap.
    #[must_use]
    pub fn minutes(&self) -> u32 {
        self.minutes
    }

    /// The expiry of a proof issued at `issued`: never later than the run, never more than the cap.
    #[must_use]
    pub fn expires_from(&self, issued: Utc) -> Utc {
        let span = i64::from(self.minutes) * MILLIS_PER_MINUTE;
        let by_lifetime = Utc::from_millis(issued.millis().saturating_add(span));
        match self.run_alive_until {
            Some(end) if end < by_lifetime => end,
            _ => by_lifetime,
        }
    }
}
