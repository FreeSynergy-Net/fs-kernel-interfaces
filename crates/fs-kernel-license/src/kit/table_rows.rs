//! The rows over the table under test: L3, L4, L7, L10 and L11.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_types_conformance::{Cx, Need, Rule, RuleId, Verdict};

use super::facts::{actions, claim, duty_facts, named, term};
use super::parse_rows::fail;
use super::{Fixture, KitCode};
use crate::{Granted, KnownPolicies, License, LicenseKey, LicenseName, NoTable, Override, Reach};

/// L3: an unstated license allows nothing but what its row names.
pub const UNSTATED: RuleId = RuleId::new("license.unstated");
/// L4: `OR` answers by the recorded choice, and only by it.
pub const CHOICE: RuleId = RuleId::new("license.choice");
/// L7: the same ask gives the same ruling.
pub const DETERMINISTIC: RuleId = RuleId::new("license.deterministic");
/// L10: every yes carries the duties its license requires.
pub const DUTIES: RuleId = RuleId::new("license.duties");
/// L11: with no table loaded nothing is allowed.
pub const FLOOR: RuleId = RuleId::new("license.floor");

fn present(table: &dyn KnownPolicies, text: &str) -> bool {
    LicenseKey::parse(text).is_ok_and(|key| table.policy(&key).is_some())
}

pub(super) struct Unstated;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Unstated {
    fn id(&self) -> RuleId {
        UNSTATED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let table = fixture.table();
        let license = License::unstated(claim(), table);
        for action in actions() {
            if license.may(&action, fixture.context()).granted().is_some() {
                return fail(KitCode::UnstatedAllows);
            }
        }
        let keeps = license.may(&term("fs:keep-private"), fixture.context());
        let row = present(table, "LicenseRef-fs-unstated");
        if row == keeps.granted().is_none() {
            return fail(KitCode::UnstatedAllows);
        }
        Verdict::Pass
    }
}

pub(super) struct Choice;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Choice {
    fn id(&self) -> RuleId {
        CHOICE
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let table = fixture.table();
        if !present(table, "MIT") || !present(table, "Apache-2.0") {
            return cx.missing(Need::new("table.MIT+Apache-2.0"));
        }
        let (around, action) = (fixture.context(), term("odrl:distribute"));
        let either = named("MIT OR Apache-2.0", table);
        if !matches!(either.may(&action, around), Ruling::NotYet(_)) {
            return fail(KitCode::ChoiceIgnored);
        }
        let Ok(chosen) = either
            .clone()
            .choose(LicenseName::parse("MIT").expect("a license"))
        else {
            return fail(KitCode::ChoiceIgnored);
        };
        let plain = named("MIT", table).may(&action, around).granted();
        let by_choice = chosen.may(&action, around).granted();
        let same = plain.as_ref().map(Granted::duties) == by_choice.as_ref().map(Granted::duties);
        let outside = either.choose(LicenseName::parse("GPL-3.0-only").expect("a license"));
        if plain.is_none() || !same || outside.is_ok() {
            return fail(KitCode::ChoiceIgnored);
        }
        Verdict::Pass
    }
}

pub(super) struct Deterministic;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Deterministic {
    fn id(&self) -> RuleId {
        DETERMINISTIC
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        for (text, _) in duty_facts() {
            let license = named(text, fixture.table());
            for action in actions() {
                let around = fixture.context();
                if license.may(&action, around) != license.may(&action, around) {
                    return fail(KitCode::NotDeterministic);
                }
            }
        }
        Verdict::Pass
    }
}

pub(super) struct Duties;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Duties {
    fn id(&self) -> RuleId {
        DUTIES
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let mut seen = false;
        for (text, duties) in duty_facts() {
            if !present(fixture.table(), text) {
                continue;
            }
            seen = true;
            let plain = named(text, fixture.table());
            let own = Override::new(
                claim(),
                fixture.context().actor().clone(),
                actions(),
                Reach::Personal,
            );
            let with_own = plain.clone().with_override(own);
            for action in actions() {
                for license in [&plain, &with_own] {
                    let answer = license.may(&action, fixture.context());
                    let Some(granted) = answer.granted() else {
                        return fail(KitCode::WrongYes);
                    };
                    if !duties.iter().all(|d| granted.duties().contains(d)) {
                        return fail(KitCode::WrongYes);
                    }
                }
            }
        }
        if seen {
            Verdict::Pass
        } else {
            cx.missing(Need::new("table.known-licenses"))
        }
    }
}

pub(super) struct Floor;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Floor {
    fn id(&self) -> RuleId {
        FLOOR
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let mut every = actions();
        every.push(term("fs:keep-private"));
        for text in ["MIT", "CC0-1.0"] {
            let license = named(text, &NoTable);
            if every
                .iter()
                .any(|a| license.may(a, fixture.context()).granted().is_some())
            {
                return fail(KitCode::FloorOpen);
            }
        }
        let unstated = License::unstated(claim(), &NoTable);
        if every
            .iter()
            .any(|a| unstated.may(a, fixture.context()).granted().is_some())
        {
            return fail(KitCode::FloorOpen);
        }
        Verdict::Pass
    }
}
