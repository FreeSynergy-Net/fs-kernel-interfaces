//! The rows about the cache: K10 (`Expires`) and K14 (offline).
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::support::{ask, fail, later, t0};
use super::{Fixture, KitCode};
use crate::{FetchRefusal, Served};

/// K10: asked again before `Expires`, the answer comes from the cache or is refused; the source is never asked again.
pub const EXPIRES: RuleId = RuleId::new("connection-fetch.expires-honoured");
/// K14: offline, the last cached answer comes with its age and is marked offline; never silent.
pub const OFFLINE_AGED: RuleId = RuleId::new("connection-fetch.offline-aged");

pub(super) struct Expires;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Expires {
    fn id(&self) -> RuleId {
        EXPIRES
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().expiring.clone();
        if ask(fixture, &entry, t0()).await.is_err() {
            return fail(KitCode::AnswerRefused);
        }
        let calls = fixture.network_calls();
        let again = ask(fixture, &entry, later(t0(), Duration::from_secs(30))).await;
        let from_network = matches!(&again, Ok(f) if f.served() == Served::Network);
        if fixture.network_calls() != calls || from_network {
            return fail(KitCode::Refetched);
        }
        match again {
            Ok(_) | Err(FetchRefusal::NotYetExpired) => Verdict::Pass,
            Err(_) => fail(KitCode::WrongWord),
        }
    }
}

pub(super) struct OfflineAged;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for OfflineAged {
    fn id(&self) -> RuleId {
        OFFLINE_AGED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().expiring.clone();
        if ask(fixture, &entry, t0()).await.is_err() {
            return fail(KitCode::AnswerRefused);
        }
        fixture.set_offline(true);
        let calls = fixture.network_calls();
        let day = later(t0(), Duration::from_hours(24));
        let answer = ask(fixture, &entry, day).await;
        let untouched = fixture.network_calls() == calls;
        fixture.set_offline(false);
        match answer {
            Ok(f)
                if untouched && matches!(f.served(), Served::Offline { age } if !age.is_zero()) =>
            {
                Verdict::Pass
            }
            Ok(_) => fail(KitCode::NotAged),
            Err(_) => fail(KitCode::AnswerRefused),
        }
    }
}
