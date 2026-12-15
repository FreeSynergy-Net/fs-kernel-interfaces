//! The rows about sameness and refusals: W7 to W9.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Need, Rule, RuleId, Verdict};

use super::answer_rows::{asked, fail};
use super::{Fixture, KitCode};
use crate::SourceRefusal;

/// W7: the same ask gives the same forecast.
pub const DETERMINISTIC: RuleId = RuleId::new("weather-source.deterministic");
/// W8: a cell outside the coverage is refused as out of coverage.
pub const OUTSIDE_COVERAGE: RuleId = RuleId::new("weather-source.outside-coverage");
/// W9: a window beyond the horizon is refused as beyond the horizon.
pub const BEYOND_HORIZON: RuleId = RuleId::new("weather-source.beyond-horizon");

pub(super) struct Deterministic;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Deterministic {
    fn id(&self) -> RuleId {
        DETERMINISTIC
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        match (asked(fixture).await, asked(fixture).await) {
            (Ok(first), Ok(second)) if first == second => Verdict::Pass,
            (Ok(_), Ok(_)) => fail(KitCode::NotDeterministic),
            _ => fail(KitCode::AnswerRefused),
        }
    }
}

pub(super) struct OutsideCoverage;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for OutsideCoverage {
    fn id(&self) -> RuleId {
        OUTSIDE_COVERAGE
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let Some(cell) = fixture.uncovered_cell() else {
            return cx.missing(Need::new("weather-source.uncovered-cell"));
        };
        match fixture
            .source()
            .forecast(cell, fixture.answered_window())
            .await
        {
            Err(refused) if refused.reason() == SourceRefusal::OutOfCoverage => Verdict::Pass,
            _ => fail(KitCode::UncoveredAnswered),
        }
    }
}

pub(super) struct BeyondHorizon;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for BeyondHorizon {
    fn id(&self) -> RuleId {
        BEYOND_HORIZON
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let Some(window) = fixture.window_beyond_horizon() else {
            return cx.missing(Need::new("weather-source.beyond-window"));
        };
        match fixture
            .source()
            .forecast(fixture.covered_cell(), window)
            .await
        {
            Err(refused) if refused.reason() == SourceRefusal::BeyondHorizon => Verdict::Pass,
            _ => fail(KitCode::HorizonAnswered),
        }
    }
}
