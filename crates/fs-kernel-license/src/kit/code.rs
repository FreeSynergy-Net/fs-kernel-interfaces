//! What a row found wrong.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A failure of a row of the kit. Message key: `license-error-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KitCode {
    /// L1: an expression did not print as written, or did not read again.
    RoundTrip,
    /// L2: a broken expression was taken, or refused without a named problem.
    BrokenTaken,
    /// L3: an unstated license allowed something beyond keeping it private (or nothing where its row says keep).
    UnstatedAllows,
    /// L4: an `OR` without a recorded choice answered, or the recorded choice answered otherwise than that license.
    ChoiceIgnored,
    /// L5: `AND` lost a duty or a prohibition.
    AndLost,
    /// L6: a fact the context lacks did not give a not-yet, or the constraint answered wrongly with it.
    MissingFactOpened,
    /// L7: two asks about the same thing differ.
    NotDeterministic,
    /// L8: an export accepted although it is looser than its source (or a source was not accepted for itself).
    ExportLooser,
    /// L9: a personal override reached the export path, or a passed-on one did not.
    OverrideTravelled,
    /// L10: a yes without a duty its license requires: a wrong yes.
    WrongYes,
    /// L12: an export kept fewer duties than its source (several permissions, or a passed-on override).
    ExportDropsDuty,
    /// L13: a source prohibition under a constraint was passed over by an export that grants the action.
    ProhibitionPassedOver,
    /// L11: with no table loaded something was allowed.
    FloorOpen,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "license-error-";
    const ALL: &'static [Self] = &[
        Self::RoundTrip,
        Self::BrokenTaken,
        Self::UnstatedAllows,
        Self::ChoiceIgnored,
        Self::AndLost,
        Self::MissingFactOpened,
        Self::NotDeterministic,
        Self::ExportLooser,
        Self::OverrideTravelled,
        Self::WrongYes,
        Self::FloorOpen,
        Self::ExportDropsDuty,
        Self::ProhibitionPassedOver,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::RoundTrip => "round-trip",
            Self::BrokenTaken => "broken-taken",
            Self::UnstatedAllows => "unstated-allows",
            Self::ChoiceIgnored => "choice-ignored",
            Self::AndLost => "and-lost",
            Self::MissingFactOpened => "missing-fact-opened",
            Self::NotDeterministic => "not-deterministic",
            Self::ExportLooser => "export-looser",
            Self::OverrideTravelled => "override-travelled",
            Self::WrongYes => "wrong-yes",
            Self::FloorOpen => "floor-open",
            Self::ExportDropsDuty => "export-drops-duty",
            Self::ProhibitionPassedOver => "prohibition-passed-over",
        }
    }
}
