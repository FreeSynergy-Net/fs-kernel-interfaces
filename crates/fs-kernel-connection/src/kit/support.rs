//! What the rows share.
//!
//! Pattern: Template Method helpers - the instant the rows run at, the verdicts, one ask.

use std::time::Duration;

use fs_kernel_types::Utc;
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::Verdict;

use super::{Fixture, KitCode};
use crate::{FetchRefusal, Fetched, SourceParams, SourceRef};

/// The instant the rows run at: a fixed instant, so a run is the same every time.
pub(super) fn t0() -> Utc {
    Utc::from_millis(1_800_000_000_000)
}

/// `at` plus `by`.
pub(super) fn later(at: Utc, by: Duration) -> Utc {
    let ms = i64::try_from(by.as_millis()).unwrap_or(i64::MAX);
    Utc::from_millis(at.millis().saturating_add(ms))
}

pub(super) fn fail(code: KitCode) -> Verdict {
    Verdict::Fail(Coded::new(code).erase())
}

/// Ask the fixture's fetcher for `entry` at `at`.
pub(super) async fn ask<F: Fixture>(
    fixture: &F,
    entry: &SourceRef,
    at: Utc,
) -> Result<Fetched, FetchRefusal> {
    fixture
        .fetcher()
        .fetch(entry, &SourceParams::none(), &fixture.ctl(at))
        .await
}

/// Whether the answer must be a refusal with exactly `word`.
pub(super) fn refused_with(answer: &Result<Fetched, FetchRefusal>, word: FetchRefusal) -> Verdict {
    match answer {
        Ok(_) => fail(KitCode::Delivered),
        Err(got) if *got == word => Verdict::Pass,
        Err(_) => fail(KitCode::WrongWord),
    }
}

/// Whether the answer must be a refusal, any word: the address is not one a source may go to, however it is written.
pub(super) fn refused_any(answer: &Result<Fetched, FetchRefusal>) -> Verdict {
    match answer {
        Ok(_) => fail(KitCode::Delivered),
        Err(_) => Verdict::Pass,
    }
}
