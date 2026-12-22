//! What a row found wrong.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A failure of a row of the kit. Message key: `connection-fetch-kit-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KitCode {
    /// The source refused an ask it must answer.
    AnswerRefused,
    /// An answer was given where a refusal is required: bytes got through.
    Delivered,
    /// A refusal, but with another word than the row requires.
    WrongWord,
    /// An answer holds more bytes than the cap of the call.
    OverCap,
    /// The source was asked again before its `Expires`.
    Refetched,
    /// An offline answer was not marked offline, or came without its age.
    NotAged,
    /// A range answer holds other bytes than the bytes asked.
    WrongBytes,
    /// A header went out that a source fetch never sends.
    ForbiddenHeader,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "connection-fetch-kit-";
    const ALL: &'static [Self] = &[
        Self::AnswerRefused,
        Self::Delivered,
        Self::WrongWord,
        Self::OverCap,
        Self::Refetched,
        Self::NotAged,
        Self::WrongBytes,
        Self::ForbiddenHeader,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::AnswerRefused => "answer-refused",
            Self::Delivered => "delivered",
            Self::WrongWord => "wrong-word",
            Self::OverCap => "over-cap",
            Self::Refetched => "refetched",
            Self::NotAged => "not-aged",
            Self::WrongBytes => "wrong-bytes",
            Self::ForbiddenHeader => "forbidden-header",
        }
    }
}
