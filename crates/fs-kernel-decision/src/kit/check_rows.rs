//! The rows of the check: C1 to C4.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Suite, SuiteId, Verdict};

use super::rows::fail;
use super::{CheckFixture, KitCode};

/// C1: a condition that holds passes.
pub const CHECK_PASSES: RuleId = RuleId::new("check.passes");
/// C2: a condition that says no refuses.
pub const CHECK_REFUSES_NO: RuleId = RuleId::new("check.refuses-no");
/// C3: a null condition refuses (fail closed, null is always refused).
pub const CHECK_REFUSES_NULL: RuleId = RuleId::new("check.refuses-null");
/// C4: the condition is fixed: the same answer twice. That no constructor takes data is a compile-fail doc test.
pub const CHECK_SEALED: RuleId = RuleId::new("check.sealed");

/// The rows C1 to C4, for every check fixture.
#[derive(Clone, Copy, Debug)]
pub struct CheckSuite;

impl<F: CheckFixture> Suite<F> for CheckSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("check")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Passes),
            Box::new(RefusesNo),
            Box::new(RefusesNull),
            Box::new(Sealed),
        ]
    }
}

struct Passes;

#[async_trait(?Send)]
impl<F: CheckFixture> Rule<F> for Passes {
    fn id(&self) -> RuleId {
        CHECK_PASSES
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        match fixture.holding().make(fixture.object()) {
            Ok(()) => Verdict::Pass,
            Err(_) => fail(KitCode::CheckRefusedYes),
        }
    }
}

struct RefusesNo;

#[async_trait(?Send)]
impl<F: CheckFixture> Rule<F> for RefusesNo {
    fn id(&self) -> RuleId {
        CHECK_REFUSES_NO
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        match fixture.failing().make(fixture.object()) {
            Err(refused) if !refused.was_null() => Verdict::Pass,
            _ => fail(KitCode::CheckLetNo),
        }
    }
}

struct RefusesNull;

#[async_trait(?Send)]
impl<F: CheckFixture> Rule<F> for RefusesNull {
    fn id(&self) -> RuleId {
        CHECK_REFUSES_NULL
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        match fixture.null().make(fixture.object()) {
            Err(refused) if refused.was_null() => Verdict::Pass,
            _ => fail(KitCode::CheckLetNull),
        }
    }
}

struct Sealed;

#[async_trait(?Send)]
impl<F: CheckFixture> Rule<F> for Sealed {
    fn id(&self) -> RuleId {
        CHECK_SEALED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let object = fixture.object();
        let same = |check: &crate::Check<F::Object>| check.make(object) == check.make(object);
        if same(fixture.holding()) && same(fixture.failing()) && same(fixture.null()) {
            Verdict::Pass
        } else {
            fail(KitCode::CheckUnstable)
        }
    }
}
