//! Why a source said no.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A refusal of a weather source. Message key: `weather-source-refusal-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceRefusal {
    /// The cell lies outside the area this source covers.
    OutOfCoverage,
    /// The window starts beyond how far ahead this source forecasts.
    BeyondHorizon,
    /// The source has nothing for this window (the window lies before its first sample).
    NoData,
    /// The source asked to be asked less often; [`crate::Refused::retry_after`] says when.
    RateLimited,
    /// The source could not be reached or answered something unreadable.
    Unavailable,
}

impl ErrorCode for SourceRefusal {
    const PREFIX: &'static str = "weather-source-refusal-";
    const ALL: &'static [Self] = &[
        Self::OutOfCoverage,
        Self::BeyondHorizon,
        Self::NoData,
        Self::RateLimited,
        Self::Unavailable,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::OutOfCoverage => "out-of-coverage",
            Self::BeyondHorizon => "beyond-horizon",
            Self::NoData => "no-data",
            Self::RateLimited => "rate-limited",
            Self::Unavailable => "unavailable",
        }
    }
}
