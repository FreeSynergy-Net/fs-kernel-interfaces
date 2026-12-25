//! What a row found wrong.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A failure of a row of the kit. Message key: `decision-error-` and the name. The parameter `case` is the number of
/// the sample, from 0.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KitCode {
    /// D1: two asks about the same input differ.
    NotDeterministic,
    /// D2: the fixture has no sample, so nothing is promised.
    NoSamples,
    /// D2: the ruling is not the promised one.
    BrokenPromise,
    /// D3: facts that cannot be read gave a yes.
    YesWithoutFacts,
    /// D4: asking wrote something.
    AskingWrote,
    /// D5: the problem kind of a no is unnamed or its status is not one of a refused ask.
    BadProblemKind,
    /// D6: a combinator did not answer as its table says.
    TableBroken,
    /// D7: the projection disagrees with the logic of the conditions.
    KleeneDisagrees,
    /// D8: silence was not passed on by the chain, or the chain passed on more than silence.
    ChainBroken,
    /// D8: a list of no rules was taken.
    EmptyTaken,
    /// D9: an input promised as not-yet was not answered with a not-yet that names what to wait on.
    NotYetMissing,
    /// A1: the adapter `Ready` answered otherwise than the rule inside.
    ReadyDiffers,
    /// D10: the collecting AND lost or reordered a reason, or answered otherwise than `and` where only one side is no.
    ReasonDropped,
    /// R1: a refusal says nothing (not even its code).
    EmptySaid,
    /// R2: a code is not a dotted word.
    CodeNotDotted,
    /// R3: an ask-first answer does not wait for `confirm`.
    AskWithoutConfirm,
    /// O1: an operator answered differently twice for one input, or wrote something.
    OperatorImpure,
    /// O2: the three-value table is broken, or a filter let an open answer through.
    OperatorTableBroken,
    /// O3: a refusal does not name its operator or has no code.
    RefusalUnnamed,
    /// O4: a router with two matching outputs did not refuse as ambiguous.
    RouterTookFirst,
    /// O5: a distributor answered differently twice or wrote something (it only lists recipients).
    DistributorActed,
    /// C1: a check refused an object whose condition holds.
    CheckRefusedYes,
    /// C2: a check let an object through whose condition says no.
    CheckLetNo,
    /// C3: a check let an object through whose condition is null.
    CheckLetNull,
    /// C4: a check answered differently twice for one object (its condition is not fixed).
    CheckUnstable,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "decision-error-";
    const ALL: &'static [Self] = &[
        Self::NotDeterministic,
        Self::NoSamples,
        Self::BrokenPromise,
        Self::YesWithoutFacts,
        Self::AskingWrote,
        Self::BadProblemKind,
        Self::TableBroken,
        Self::KleeneDisagrees,
        Self::ChainBroken,
        Self::EmptyTaken,
        Self::NotYetMissing,
        Self::ReadyDiffers,
        Self::ReasonDropped,
        Self::EmptySaid,
        Self::CodeNotDotted,
        Self::AskWithoutConfirm,
        Self::OperatorImpure,
        Self::OperatorTableBroken,
        Self::RefusalUnnamed,
        Self::RouterTookFirst,
        Self::DistributorActed,
        Self::CheckRefusedYes,
        Self::CheckLetNo,
        Self::CheckLetNull,
        Self::CheckUnstable,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NotDeterministic => "not-deterministic",
            Self::NoSamples => "no-samples",
            Self::BrokenPromise => "broken-promise",
            Self::YesWithoutFacts => "yes-without-facts",
            Self::AskingWrote => "asking-wrote",
            Self::BadProblemKind => "bad-problem-kind",
            Self::TableBroken => "table-broken",
            Self::KleeneDisagrees => "kleene-disagrees",
            Self::ChainBroken => "chain-broken",
            Self::EmptyTaken => "empty-taken",
            Self::NotYetMissing => "not-yet-missing",
            Self::ReadyDiffers => "ready-differs",
            Self::ReasonDropped => "reason-dropped",
            Self::EmptySaid => "empty-said",
            Self::CodeNotDotted => "code-not-dotted",
            Self::AskWithoutConfirm => "ask-without-confirm",
            Self::OperatorImpure => "operator-impure",
            Self::OperatorTableBroken => "operator-table-broken",
            Self::RefusalUnnamed => "refusal-unnamed",
            Self::RouterTookFirst => "router-took-first",
            Self::DistributorActed => "distributor-acted",
            Self::CheckRefusedYes => "check-refused-yes",
            Self::CheckLetNo => "check-let-no",
            Self::CheckLetNull => "check-let-null",
            Self::CheckUnstable => "check-unstable",
        }
    }
}
