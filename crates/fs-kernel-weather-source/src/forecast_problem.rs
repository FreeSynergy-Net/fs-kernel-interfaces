//! Why a forecast or a sample could not be built.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A forecast or sample that is not well formed. Message key: `weather-source-problem-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ForecastProblem {
    /// A sample with neither a reading nor a code says nothing.
    EmptySample,
    /// A sample names one quantity twice.
    DuplicateQuantity,
    /// A forecast without a sample says nothing.
    NoSamples,
    /// The samples are not in strictly rising order of time.
    OutOfOrder,
    /// The forecast expires before it was issued.
    ExpiresBeforeIssued,
}

impl ErrorCode for ForecastProblem {
    const PREFIX: &'static str = "weather-source-problem-";
    const ALL: &'static [Self] = &[
        Self::EmptySample,
        Self::DuplicateQuantity,
        Self::NoSamples,
        Self::OutOfOrder,
        Self::ExpiresBeforeIssued,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::EmptySample => "empty-sample",
            Self::DuplicateQuantity => "duplicate-quantity",
            Self::NoSamples => "no-samples",
            Self::OutOfOrder => "out-of-order",
            Self::ExpiresBeforeIssued => "expires-before-issued",
        }
    }
}
