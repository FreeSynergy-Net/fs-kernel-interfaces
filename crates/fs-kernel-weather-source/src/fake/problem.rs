//! Why the sample data could not be read.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A sample file that is not well formed. Message key: `weather-source-fake-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataProblem {
    /// The text is not the TOML shape of the sample file.
    NotReadable,
    /// A name, number, unit, time, licence or code in it is not valid.
    BadValue,
    /// A sample reads a quantity the file's vocabulary does not list.
    UnknownQuantity,
    /// The samples do not make a forecast (order, duplicates, empty).
    NotAForecast,
}

impl ErrorCode for DataProblem {
    const PREFIX: &'static str = "weather-source-fake-";
    const ALL: &'static [Self] = &[
        Self::NotReadable,
        Self::BadValue,
        Self::UnknownQuantity,
        Self::NotAForecast,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NotReadable => "not-readable",
            Self::BadValue => "bad-value",
            Self::UnknownQuantity => "unknown-quantity",
            Self::NotAForecast => "not-a-forecast",
        }
    }
}
