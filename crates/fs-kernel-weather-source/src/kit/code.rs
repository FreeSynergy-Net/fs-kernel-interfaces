//! What a row found wrong.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A failure of a row of the kit. Message key: `weather-source-kit-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KitCode {
    /// W1: the source refused an ask it must answer.
    AnswerRefused,
    /// W2: the forecast names another source than the one that gave it.
    WrongSource,
    /// W3: the forecast is about another cell than the one asked.
    WrongCell,
    /// W4: a reading is of a quantity the source does not list, or in another unit than its vocabulary says.
    UnitOrQuantity,
    /// W5: a sample lies outside the asked window.
    OutsideWindow,
    /// W6: the forecast expires at the instant it is issued or before.
    StaleOnArrival,
    /// W7: the same ask gave two different forecasts.
    NotDeterministic,
    /// W8: a cell outside the coverage was answered, or refused with another reason.
    UncoveredAnswered,
    /// W9: a window beyond the horizon was answered, or refused with another reason.
    HorizonAnswered,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "weather-source-kit-";
    const ALL: &'static [Self] = &[
        Self::AnswerRefused,
        Self::WrongSource,
        Self::WrongCell,
        Self::UnitOrQuantity,
        Self::OutsideWindow,
        Self::StaleOnArrival,
        Self::NotDeterministic,
        Self::UncoveredAnswered,
        Self::HorizonAnswered,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::AnswerRefused => "answer-refused",
            Self::WrongSource => "wrong-source",
            Self::WrongCell => "wrong-cell",
            Self::UnitOrQuantity => "unit-or-quantity",
            Self::OutsideWindow => "outside-window",
            Self::StaleOnArrival => "stale-on-arrival",
            Self::NotDeterministic => "not-deterministic",
            Self::UncoveredAnswered => "uncovered-answered",
            Self::HorizonAnswered => "horizon-answered",
        }
    }
}
