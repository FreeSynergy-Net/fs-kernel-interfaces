//! Why the recorded data could not be read.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A data file that is not well formed. Message key: `connection-fake-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataProblem {
    /// The text is not the TOML shape of the sample file.
    NotReadable,
    /// A name, address, host list, number or media type in it is not valid.
    BadValue,
}

impl ErrorCode for DataProblem {
    const PREFIX: &'static str = "connection-fake-";
    const ALL: &'static [Self] = &[Self::NotReadable, Self::BadValue];

    fn as_str(self) -> &'static str {
        match self {
            Self::NotReadable => "not-readable",
            Self::BadValue => "bad-value",
        }
    }
}
