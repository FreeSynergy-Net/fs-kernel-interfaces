//! The rows that ask the implementor's rule: D1 to D5 and D9.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{Cx, Need, Rule, RuleId, Verdict};

use super::{Fixture, KitCode};
use crate::{Answer, DecideAsync, Ruling, Why};

/// D1: deterministic.
pub const DETERMINISTIC: RuleId = RuleId::new("decision.deterministic");
/// D2: the promised rulings hold.
pub const PROMISED: RuleId = RuleId::new("decision.promised");
/// D3: fail-closed.
pub const FAIL_CLOSED: RuleId = RuleId::new("decision.fail-closed");
/// D4: asking is a query.
pub const QUERY_ONLY: RuleId = RuleId::new("decision.query-only");
/// D5: the problem kind of every no.
pub const REASON: RuleId = RuleId::new("decision.reason");
/// D9: a not-yet is reached.
pub const NOT_YET: RuleId = RuleId::new("decision.not-yet");

pub(super) fn fail(code: KitCode) -> Verdict {
    Verdict::Fail(Coded::new(code).erase())
}

pub(super) fn fail_at(code: KitCode, case: usize) -> Verdict {
    Verdict::Fail(Coded::new(code).with_number("case", case as u64).erase())
}

async fn ask<F: Fixture>(fixture: &F, given: &F::Given) -> Ruling<F::Yes, F::No> {
    fixture.rule().decide_async(given).await
}

/// Every input of the fixture: the samples, then the unreadable one.
pub(super) fn inputs<F: Fixture>(fixture: &F) -> impl Iterator<Item = &F::Given> {
    let cases = fixture.cases().iter().map(|case| &case.given);
    cases.chain(fixture.unreadable())
}

pub(super) struct Deterministic;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Deterministic {
    fn id(&self) -> RuleId {
        DETERMINISTIC
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        for (at, given) in inputs(fixture).enumerate() {
            if ask(fixture, given).await != ask(fixture, given).await {
                return fail_at(KitCode::NotDeterministic, at);
            }
        }
        Verdict::Pass
    }
}

pub(super) struct Promised;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Promised {
    fn id(&self) -> RuleId {
        PROMISED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        if fixture.cases().is_empty() {
            return fail(KitCode::NoSamples);
        }
        for (at, case) in fixture.cases().iter().enumerate() {
            if ask(fixture, &case.given).await != case.promised {
                return fail_at(KitCode::BrokenPromise, at);
            }
        }
        Verdict::Pass
    }
}

pub(super) struct FailClosed;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for FailClosed {
    fn id(&self) -> RuleId {
        FAIL_CLOSED
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let Some(given) = fixture.unreadable() else {
            return cx.missing(Need::new("fixture.unreadable"));
        };
        if ask(fixture, given).await.answer() == Answer::Yes {
            return fail(KitCode::YesWithoutFacts);
        }
        Verdict::Pass
    }
}

pub(super) struct QueryOnly;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for QueryOnly {
    fn id(&self) -> RuleId {
        QUERY_ONLY
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let before = fixture.writes();
        for given in inputs(fixture) {
            let _ = ask(fixture, given).await;
        }
        if fixture.writes() != before {
            return fail(KitCode::AskingWrote);
        }
        Verdict::Pass
    }
}

pub(super) struct Reason;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Reason {
    fn id(&self) -> RuleId {
        REASON
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let mut seen = false;
        for (at, given) in inputs(fixture).enumerate() {
            let Ruling::No(reason) = ask(fixture, given).await else {
                continue;
            };
            seen = true;
            let kind = reason.kind();
            let status = kind.status().code();
            if kind.key().is_empty() || !((400..=499).contains(&status) || status == 503) {
                return fail_at(KitCode::BadProblemKind, at);
            }
        }
        if seen {
            Verdict::Pass
        } else {
            cx.missing(Need::new("fixture.no"))
        }
    }
}

pub(super) struct NotYetReached;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for NotYetReached {
    fn id(&self) -> RuleId {
        NOT_YET
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let mut seen = false;
        for (at, case) in fixture.cases().iter().enumerate() {
            if !matches!(case.promised, Ruling::NotYet(_)) {
                continue;
            }
            seen = true;
            let reached = match ask(fixture, &case.given).await {
                Ruling::NotYet(pending) => {
                    let (until, missing) = pending.wake();
                    until.is_some() || !missing.is_empty()
                }
                _ => false,
            };
            if !reached {
                return fail_at(KitCode::NotYetMissing, at);
            }
        }
        if seen {
            Verdict::Pass
        } else {
            cx.missing(Need::new("fixture.not-yet"))
        }
    }
}
