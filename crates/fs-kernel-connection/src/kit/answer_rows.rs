//! The rows about what a good answer looks like and what never goes out: K1 and K11.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::support::{ask, fail, t0};
use super::{Fixture, KitCode};

/// K1: a good entry is answered, with bytes inside the cap and a name for the attribution.
pub const ANSWER: RuleId = RuleId::new("connection-fetch.answer");
/// K11: no credential, cookie, `Authorization`, `Referer` or proxy credential ever goes out.
pub const NO_CREDENTIAL_SENT: RuleId = RuleId::new("connection-fetch.no-credential-sent");

pub(super) struct Answer;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Answer {
    fn id(&self) -> RuleId {
        ANSWER
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ok.clone();
        let Ok(fetched) = ask(fixture, &entry, t0()).await else {
            return fail(KitCode::AnswerRefused);
        };
        if fetched.bytes().len() > fixture.ctl(t0()).size_cap().bytes() {
            return fail(KitCode::OverCap);
        }
        Verdict::Pass
    }
}

pub(super) struct NoCredentialSent;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for NoCredentialSent {
    fn id(&self) -> RuleId {
        NO_CREDENTIAL_SENT
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ok.clone();
        let redirected = fixture.scenarios().redirect_off_list.clone();
        let _ = ask(fixture, &entry, t0()).await;
        let _ = ask(fixture, &redirected, t0()).await;
        if fixture
            .sent_headers()
            .iter()
            .any(crate::HeaderName::is_forbidden)
        {
            return fail(KitCode::ForbiddenHeader);
        }
        Verdict::Pass
    }
}
