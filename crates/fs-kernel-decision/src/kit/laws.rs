//! The laws D6 to D8 and D10, replayed over the answers of the implementor's own samples.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::replay::Replay;
use super::rows::fail;
use super::{Fixture, KitCode};
use crate::{
    All, Any, Both, Decide, DecideAsync, FirstSays, Needed, Not, Pending, Reasons, Ruling,
};

/// D6: the tables of the combinators.
pub const LAW_TABLE: RuleId = RuleId::new("decision.law-table");
/// D7: the projection onto the logic of the conditions.
pub const LAW_KLEENE: RuleId = RuleId::new("decision.law-kleene");
/// D8: silence and empty lists.
pub const LAW_SILENCE: RuleId = RuleId::new("decision.law-silence");
/// D10: the collecting AND.
pub const LAW_KEEPING: RuleId = RuleId::new("decision.law-keeping");

/// Which of the four a ruling is: the place in the tables below.
#[derive(Clone, Copy, PartialEq)]
enum Said {
    Yes,
    No,
    Nothing,
    NotYet,
}

fn said<Y, N>(ruling: &Ruling<Y, N>) -> Said {
    match ruling {
        Ruling::Yes(_) => Said::Yes,
        Ruling::No(_) => Said::No,
        Ruling::Nothing => Said::Nothing,
        Ruling::NotYet(_) => Said::NotYet,
    }
}

const Y: Said = Said::Yes;
const N: Said = Said::No;
const O: Said = Said::Nothing;
const W: Said = Said::NotYet;

/// Left row, right column, in the order yes, no, nothing, not-yet. A nothing is no say, never a yes.
const AND: [[Said; 4]; 4] = [[Y, N, O, W], [N, N, N, N], [O, N, O, O], [W, N, O, W]];
const OR: [[Said; 4]; 4] = [[Y, Y, Y, Y], [Y, N, O, W], [Y, O, O, W], [Y, W, W, W]];
const NOT: [Said; 4] = [N, Y, O, W];

/// What the rule answers to its samples, and a nothing and a not-yet.
async fn answers<F: Fixture>(fixture: &F) -> Vec<Ruling<F::Yes, F::No>> {
    let mut all = vec![
        Ruling::Nothing,
        Ruling::NotYet(Pending::missing(Needed::unreadable())),
    ];
    for case in fixture.cases() {
        all.push(fixture.rule().decide_async(&case.given).await);
    }
    all
}

/// Whether `rule`, asked both ways, answers `want`.
async fn says<D>(rule: &D, want: Said) -> bool
where
    D: Decide<()> + DecideAsync<(), Yes = <D as Decide<()>>::Yes, No = <D as Decide<()>>::No>,
{
    said(&Decide::decide(rule, &())) == want && said(&rule.decide_async(&()).await) == want
}

pub(super) struct Table;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Table {
    fn id(&self) -> RuleId {
        LAW_TABLE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let all = answers(fixture).await;
        for left in &all {
            let l = said(left) as usize;
            if !says(&Not(Replay(left.clone())), NOT[l]).await {
                return fail(KitCode::TableBroken);
            }
            for right in &all {
                let r = said(right) as usize;
                let pair = || vec![Replay(left.clone()), Replay(right.clone())];
                let (Ok(and), Ok(or)) = (All::of(pair()), Any::of(pair())) else {
                    return fail(KitCode::TableBroken);
                };
                let both = Both(Replay(left.clone()), Replay(right.clone()));
                if !(says(&and, AND[l][r]).await
                    && says(&or, OR[l][r]).await
                    && says(&both, AND[l][r]).await)
                {
                    return fail(KitCode::TableBroken);
                }
            }
        }
        Verdict::Pass
    }
}

pub(super) struct Kleene;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Kleene {
    fn id(&self) -> RuleId {
        LAW_KLEENE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let all = answers(fixture).await;
        for left in &all {
            let own = left.answer();
            let twice = Not(Not(Replay(left.clone())));
            if left.clone().not().answer() != own.not()
                || Decide::decide(&twice, &()).answer() != own
            {
                return fail(KitCode::KleeneDisagrees);
            }
            for right in &all {
                let and = left.clone().and(right.clone(), |first, _| first);
                let or = left.clone().or(right.clone(), |first, _| first);
                if and.answer() != own.and(right.answer()) || or.answer() != own.or(right.answer())
                {
                    return fail(KitCode::KleeneDisagrees);
                }
            }
        }
        Verdict::Pass
    }
}

pub(super) struct Silence;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Silence {
    fn id(&self) -> RuleId {
        LAW_SILENCE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        if All::<F::Rule>::of(Vec::new()).is_ok()
            || Any::<F::Rule>::of(Vec::new()).is_ok()
            || FirstSays::<F::Rule>::of(Vec::new()).is_ok()
        {
            return fail(KitCode::EmptyTaken);
        }
        let all = answers(fixture).await;
        for left in &all {
            for right in &all {
                let want = if said(left) == Said::Nothing {
                    right
                } else {
                    left
                };
                let parts = vec![Replay(left.clone()), Replay(right.clone())];
                let Ok(chain) = FirstSays::of(parts) else {
                    return fail(KitCode::ChainBroken);
                };
                if Decide::decide(&chain, &()) != *want || chain.decide_async(&()).await != *want {
                    return fail(KitCode::ChainBroken);
                }
            }
        }
        Verdict::Pass
    }
}

pub(super) struct Keeping;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Keeping {
    fn id(&self) -> RuleId {
        LAW_KEEPING
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let all = answers(fixture).await;
        for left in &all {
            for right in &all {
                let one = |ruling: &Ruling<F::Yes, F::No>| ruling.clone().map_no(Reasons::one);
                let kept = one(left).and_keeping(one(right), |first, _| first);
                let want = match (left, right) {
                    (Ruling::No(first), Ruling::No(second)) => {
                        Ruling::No(Reasons::one(first.clone()).join(Reasons::one(second.clone())))
                    }
                    _ => one(left).and(one(right), |first, _| first),
                };
                if kept != want {
                    return fail(KitCode::ReasonDropped);
                }
            }
        }
        Verdict::Pass
    }
}
