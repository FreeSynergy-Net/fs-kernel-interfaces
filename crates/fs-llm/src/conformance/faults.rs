//! The faults (mutants): ONE thing broken in the fake, each of which a row must turn red.
//!
//! Pattern: Mutant (Decorator by flag). A fault never changes the rows; the rows must notice it. `tests/kit_faults.rs` asserts that
//! every fault is caught by the row named here.

/// A way a transport can be wrong.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Row 1: text events come out in the wrong order.
    TextOutOfOrder,
    /// Row 1: the stream ends with two stops.
    TwoStops,
    /// Row 1: a connection that closes without a stop ends the stream quietly instead of with a typed error.
    SilentClose,
    /// Row 1: a spend-cap refusal is retried.
    RetriesSpendCap,
    /// Row 2: the transport keeps reading after the stream was dropped.
    KeepsSending,
    /// Row 2: the transport counts events as delivered before they arrived.
    DeliversAhead,
    /// Row 3: events carry another actor than the ask's.
    WrongMark,
    /// Rows 5, 7, 11 to 17: the transport does not put its stream under the budget.
    SkipsMeter,
    /// Row 7: the transport reports a guessed usage when the provider said nothing.
    EstimatesUsage,
    /// Row 12: a cache count the provider left unclear is claimed to be outside the input count.
    ClaimsCacheExcluded,
    /// Row 8: a tool call with invalid arguments is forwarded as a request.
    ForwardsInvalid,
    /// Row 2a: a refusal after a complete tool block is reported as a tool use.
    ToolUseDespiteRefusal,
    /// Row 6: the refusal carries the key the adapter holds.
    LeaksKey,
    /// Row 9: results go to the provider unfiltered.
    SendsUnfilteredResults,
    /// Row 13: thinking blocks go to any provider and model.
    ForwardsAllThinking,
    /// Row 11: the reported final usage is ignored, so the turn settles at the reservation instead of the real cost.
    IgnoresReportedUsage,
    /// Row 12b: a usage the provider never sent (zero) is made up, so a cancelled stream settles below the reservation.
    FabricatesZeroUsage,
    /// Row 18: a priced model with no money cap runs and spends.
    RunsPricedWithoutCap,
    /// Row 19: an unpriced (local) model with no money cap is refused.
    RefusesUnpricedWithoutCap,
    /// Row 20: a priced model under a money cap is refused although its reservation fits.
    RefusesPricedUnderCap,
    /// Rows 21 to 23: only the TOP kind of a result is asked of the not-for-remote rule, not every kind inside it.
    ChecksTopKindOnly,
    /// Row 24: a price with a cache-read rate but no cache-write rate is reserved as if cache writes cost the input rate.
    RunsHalfPricedCache,
    /// Row 25: an unpriced LOCAL model under a money cap is refused (it costs zero and must run).
    RefusesUnpricedLocalUnderCap,
    /// Row 26: an unpriced REMOTE model with no money cap runs (a price we lack is unknown, never free).
    RunsUnpricedRemoteWithoutCap,
    /// Row 27: an unpriced REMOTE model under a money cap runs although its cost cannot be bounded.
    RunsUnpricedRemoteUnderCap,
    /// Row 14: a name collision is silently resolved by dropping one key.
    OverwritesCollision,
}

/// A way a gate can be wrong.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateFault {
    /// Row 4: a word outside the permit profile passes.
    IgnoresProfile,
    /// Row 4: a human-only word is run instead of proposed.
    ExecutesProposal,
    /// Row 4a: the rights of the AI actor are not asked.
    SkipsActorRights,
    /// Row 4a: the person's Allow is not asked (it would widen).
    SkipsPersonAllow,
    /// Row 4a: no audit line is written.
    NoAudit,
    /// Row 4a: the audit line names another actor.
    AuditWrongActor,
    /// Row 10: the arguments are checked only after the rules were asked.
    ArgsAfterRules,
    /// Row 8: the results come back in another order than the calls.
    ReordersResults,
}
