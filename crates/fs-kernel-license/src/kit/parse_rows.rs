//! The rows about the written form: L1 and L2.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::{Fixture, KitCode};
use crate::{LicenseName, LicenseProblem};

/// L1: an expression prints as written and reads again.
pub const ROUND_TRIP: RuleId = RuleId::new("license.round-trip");
/// L2: a broken expression is refused with a named problem.
pub const REFUSES_BROKEN: RuleId = RuleId::new("license.refuses-broken");

pub(super) fn fail(code: KitCode) -> Verdict {
    Verdict::Fail(Coded::new(code).erase())
}

pub(super) struct RoundTrip;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for RoundTrip {
    fn id(&self) -> RuleId {
        ROUND_TRIP
    }

    async fn check(&self, _: &mut F, _: &Cx) -> Verdict {
        let written = [
            "MIT",
            "MIT OR Apache-2.0",
            "Apache-2.0 AND MIT",
            "GPL-2.0-only WITH Classpath-exception-2.0",
            "LicenseRef-fs-unstated",
        ];
        for text in written {
            let Ok(name) = LicenseName::parse(text) else {
                return fail(KitCode::RoundTrip);
            };
            if name.as_str() != text || LicenseName::parse(name.as_str()).as_ref() != Ok(&name) {
                return fail(KitCode::RoundTrip);
            }
        }
        Verdict::Pass
    }
}

pub(super) struct RefusesBroken;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for RefusesBroken {
    fn id(&self) -> RuleId {
        REFUSES_BROKEN
    }

    async fn check(&self, _: &mut F, _: &Cx) -> Verdict {
        let named = matches!(
            LicenseName::parse("MIT OR"),
            Err(LicenseProblem::Syntax { .. })
        ) && matches!(
            LicenseName::parse("MIT AND"),
            Err(LicenseProblem::Syntax { .. })
        ) && LicenseName::parse("  ").err() == Some(LicenseProblem::Empty);
        if named {
            Verdict::Pass
        } else {
            fail(KitCode::BrokenTaken)
        }
    }
}
