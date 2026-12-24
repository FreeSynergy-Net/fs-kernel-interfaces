//! The rows of the operator family: O1 to O5.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types_conformance::{Cx, Need, Rule, RuleId, Suite, SuiteId, Verdict};

use super::rows::fail;
use super::{KitCode, OperatorFixture};
use crate::{Answer, ROUTER_AMBIGUOUS, ReasonCode};

/// O1: operators are pure.
pub const OPERATOR_PURE: RuleId = RuleId::new("operator.pure");
/// O2: the three-value table (Kleene) and what a filter's ruling does with `Open`.
pub const OPERATOR_THREE_VALUES: RuleId = RuleId::new("operator.three-values");
/// O3: a refusal names the operator and a code.
pub const OPERATOR_REFUSAL_NAMES: RuleId = RuleId::new("operator.refusal-names");
/// O4: a router with two matches refuses.
pub const OPERATOR_ROUTER_AMBIGUOUS: RuleId = RuleId::new("operator.router-ambiguous");
/// O5: a distributor returns a list and nothing else.
pub const OPERATOR_DISTRIBUTOR_LIST: RuleId = RuleId::new("operator.distributor-list");

fn code() -> ReasonCode {
    ReasonCode::parse("operator.kit-sample").expect("a code")
}

/// The rows O1 to O5, for every operator family fixture.
#[derive(Clone, Copy, Debug)]
pub struct OperatorSuite;

impl<F: OperatorFixture> Suite<F> for OperatorSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("operator")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Pure),
            Box::new(ThreeValues),
            Box::new(RefusalNames),
            Box::new(RouterAmbiguous),
            Box::new(DistributorList),
        ]
    }
}

struct Pure;

#[async_trait(?Send)]
impl<F: OperatorFixture> Rule<F> for Pure {
    fn id(&self) -> RuleId {
        OPERATOR_PURE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let before = fixture.writes();
        let (filter, router, distributor) =
            (fixture.filter(), fixture.router(), fixture.distributor());
        let stable = |a: &dyn crate::Operator| (a.kind().clone(), a.version());
        for given in fixture.givens() {
            let same = filter.judge(given) == filter.judge(given)
                && router.matches(given) == router.matches(given)
                && distributor.recipients(given) == distributor.recipients(given)
                && stable(filter) == stable(filter)
                && stable(router) == stable(router)
                && stable(distributor) == stable(distributor);
            if !same {
                return fail(KitCode::OperatorImpure);
            }
        }
        if fixture.writes() == before {
            Verdict::Pass
        } else {
            fail(KitCode::OperatorImpure)
        }
    }
}

struct ThreeValues;

#[async_trait(?Send)]
impl<F: OperatorFixture> Rule<F> for ThreeValues {
    fn id(&self) -> RuleId {
        OPERATOR_THREE_VALUES
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        use Answer::{No, Open, Yes};
        let all = [Yes, No, Open];
        // Left row, right column: Kleene AND / OR, and NOT (NOT open = open).
        let and = [[Yes, No, Open], [No, No, No], [Open, No, Open]];
        let or = [[Yes, Yes, Yes], [Yes, No, Open], [Yes, Open, Open]];
        for (l, left) in all.iter().enumerate() {
            if left.not() != [No, Yes, Open][l] {
                return fail(KitCode::OperatorTableBroken);
            }
            for (r, right) in all.iter().enumerate() {
                if left.and(*right) != and[l][r] || left.or(*right) != or[l][r] {
                    return fail(KitCode::OperatorTableBroken);
                }
            }
        }
        // A filter's ruling follows its judgment, and open never lets anything through.
        let filter = fixture.filter();
        for given in fixture.givens() {
            let ruling = filter.ruling(given, &code());
            let judged = filter.judge(given);
            if ruling.answer() != judged || ruling.is_yes() != (judged == Yes) {
                return fail(KitCode::OperatorTableBroken);
            }
        }
        Verdict::Pass
    }
}

struct RefusalNames;

#[async_trait(?Send)]
impl<F: OperatorFixture> Rule<F> for RefusalNames {
    fn id(&self) -> RuleId {
        OPERATOR_REFUSAL_NAMES
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let Some(given) = fixture.ambiguous() else {
            return cx.missing(Need::new("fixture.ambiguous"));
        };
        let router = fixture.router();
        // The refusal of a router that took no single output names the router and has a stable code.
        match router.route(given) {
            Err(no) if no.by() == router.kind() && !crate::Why::code(&no).as_str().is_empty() => {
                Verdict::Pass
            }
            _ => fail(KitCode::RefusalUnnamed),
        }
    }
}

struct RouterAmbiguous;

#[async_trait(?Send)]
impl<F: OperatorFixture> Rule<F> for RouterAmbiguous {
    fn id(&self) -> RuleId {
        OPERATOR_ROUTER_AMBIGUOUS
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let Some(given) = fixture.ambiguous() else {
            return cx.missing(Need::new("fixture.ambiguous"));
        };
        let router = fixture.router();
        if router.matches(given).len() < 2 {
            return fail(KitCode::RouterTookFirst);
        }
        match router.route(given) {
            Err(no) if crate::Why::code(&no) == ROUTER_AMBIGUOUS => Verdict::Pass,
            _ => fail(KitCode::RouterTookFirst),
        }
    }
}

struct DistributorList;

#[async_trait(?Send)]
impl<F: OperatorFixture> Rule<F> for DistributorList {
    fn id(&self) -> RuleId {
        OPERATOR_DISTRIBUTOR_LIST
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let before = fixture.writes();
        let distributor = fixture.distributor();
        let listed = fixture.givens().iter().all(|given| {
            let list = distributor.recipients(given);
            list == distributor.recipients(given)
        });
        if listed && fixture.writes() == before {
            Verdict::Pass
        } else {
            fail(KitCode::DistributorActed)
        }
    }
}
