//! The rows about byte ranges: K20 to K24.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types::Utc;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::support::{fail, refused_with, t0};
use super::{Fixture, KitCode};
use crate::{ByteRange, FetchRefusal, Fetched, ParamMember, SourceParams, SourceRef};

/// K20: a range is honoured: exactly the bytes asked come back.
pub const RANGE_HONOURED: RuleId = RuleId::new("connection-fetch.range-honoured");
/// K21: the size cap applies to the RANGE length: a longer range is refused, and nothing goes out.
pub const RANGE_CAP: RuleId = RuleId::new("connection-fetch.range-cap");
/// K22: a server that ignores `Range` and answers the whole body is refused, never handed over as the range.
pub const RANGE_WHOLE_BODY: RuleId = RuleId::new("connection-fetch.range-whole-body");
/// K23: a range outside the file is refused as range-not-satisfiable.
pub const RANGE_OUTSIDE: RuleId = RuleId::new("connection-fetch.range-outside");
/// K24: a range answered with the wrong length, or a `Content-Range` that does not match, is refused as bad-range.
pub const RANGE_WRONG_LENGTH: RuleId = RuleId::new("connection-fetch.range-wrong-length");

async fn ask_range<F: Fixture>(
    fixture: &F,
    entry: &SourceRef,
    start: u64,
    len: u64,
    at: Utc,
) -> Result<Fetched, FetchRefusal> {
    let Ok(range) = ByteRange::new(start, len) else {
        return Err(FetchRefusal::Unknown);
    };
    let Ok(params) = SourceParams::none().with(ParamMember::Range(range)) else {
        return Err(FetchRefusal::Unknown);
    };
    fixture
        .fetcher()
        .fetch(entry, &params, &fixture.ctl(at))
        .await
}

pub(super) struct Honoured;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Honoured {
    fn id(&self) -> RuleId {
        RANGE_HONOURED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ranged.clone();
        let whole = fixture.scenarios().ranged_content.clone();
        let Ok(got) = ask_range(fixture, &entry, 10, 20, t0()).await else {
            return fail(KitCode::AnswerRefused);
        };
        match whole.get(10..30) {
            Some(want) if got.bytes() == want => Verdict::Pass,
            _ => fail(KitCode::WrongBytes),
        }
    }
}

pub(super) struct Capped;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Capped {
    fn id(&self) -> RuleId {
        RANGE_CAP
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ranged.clone();
        let over = fixture.ctl(t0()).size_cap().bytes() as u64 + 1;
        let before = fixture.network_calls();
        let answer = ask_range(fixture, &entry, 0, over, t0()).await;
        if fixture.network_calls() != before {
            return fail(KitCode::Delivered);
        }
        refused_with(&answer, FetchRefusal::TooBig)
    }
}

pub(super) struct WholeBody;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for WholeBody {
    fn id(&self) -> RuleId {
        RANGE_WHOLE_BODY
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().range_ignored.clone();
        refused_with(
            &ask_range(fixture, &entry, 10, 20, t0()).await,
            FetchRefusal::BadRange,
        )
    }
}

pub(super) struct Outside;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Outside {
    fn id(&self) -> RuleId {
        RANGE_OUTSIDE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ranged.clone();
        let size = fixture.scenarios().ranged_content.len() as u64;
        refused_with(
            &ask_range(fixture, &entry, size + 5, 10, t0()).await,
            FetchRefusal::RangeNotSatisfiable,
        )
    }
}

pub(super) struct WrongLength;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for WrongLength {
    fn id(&self) -> RuleId {
        RANGE_WRONG_LENGTH
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let short = fixture.scenarios().range_short.clone();
        let mismatch = fixture.scenarios().range_mismatch.clone();
        for entry in [short, mismatch] {
            let answer = ask_range(fixture, &entry, 10, 20, t0()).await;
            let verdict = refused_with(&answer, FetchRefusal::BadRange);
            if !matches!(verdict, Verdict::Pass) {
                return verdict;
            }
        }
        Verdict::Pass
    }
}
