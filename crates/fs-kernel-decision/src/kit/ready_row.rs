//! The law of `Ready`, for synchronous rules only.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::rows::{fail_at, inputs};
use super::{Fixture, KitCode};
use crate::{Decide, DecideAsync, Ready};

/// A1: `Ready(rule)` answers as `rule`.
pub const READY: RuleId = RuleId::new("decision.ready");

pub(super) struct ReadyAsRule;

#[async_trait(?Send)]
impl<F, D> Rule<F> for ReadyAsRule
where
    F: Fixture<Rule = Ready<D>>,
    D: Decide<F::Given, Yes = F::Yes, No = F::No>,
{
    fn id(&self) -> RuleId {
        READY
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let adapter = fixture.rule();
        for (at, given) in inputs(fixture).enumerate() {
            let own = adapter.0.decide(given);
            if Decide::decide(adapter, given) != own || adapter.decide_async(given).await != own {
                return fail_at(KitCode::ReadyDiffers, at);
            }
        }
        Verdict::Pass
    }
}
