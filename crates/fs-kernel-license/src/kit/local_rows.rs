//! The rows that build their own two-row table: L5 and L6.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_types::Utc;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::facts::{named, operand, term};
use super::parse_rows::fail;
use super::{Fixture, KitCode};
use crate::{Duty, LicenseKey, Permission, Policy, PolicyTable, Rule as LicenseRule, Until};

/// L5: `AND` is the union of the duties and the prohibitions.
pub const AND_UNION: RuleId = RuleId::new("license.and-union");
/// L6: a fact the context lacks is a not-yet, never a yes.
pub const MISSING_FACT: RuleId = RuleId::new("license.missing-fact");

fn key(text: &str) -> LicenseKey {
    LicenseKey::parse(text).expect("a license")
}

pub(super) struct AndUnion;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for AndUnion {
    fn id(&self) -> RuleId {
        AND_UNION
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let (distribute, commercialize) = (term("odrl:distribute"), term("odrl:commercialize"));
        let a = Policy::nothing()
            .permit(
                Permission::of(LicenseRule::on(distribute.clone()))
                    .with_duty(Duty::of(term("odrl:attribute"))),
            )
            .prohibit(LicenseRule::on(commercialize.clone()));
        let b = Policy::nothing()
            .permit(
                Permission::of(LicenseRule::on(distribute.clone()))
                    .with_duty(Duty::of(term("odrl:shareAlike"))),
            )
            .permit(Permission::of(LicenseRule::on(commercialize.clone())));
        let table = PolicyTable::new()
            .with_row(key("LicenseRef-kit-a"), a)
            .with_row(key("LicenseRef-kit-b"), b);
        let both = named("LicenseRef-kit-a AND LicenseRef-kit-b", &table);
        let around = fixture.context();
        let carries = both.may(&distribute, around).granted().is_some_and(|g| {
            g.duties().contains(&Duty::of(term("odrl:attribute")))
                && g.duties().contains(&Duty::of(term("odrl:shareAlike")))
        });
        let keeps_ban = matches!(both.may(&commercialize, around), Ruling::No(_));
        if carries && keeps_ban {
            Verdict::Pass
        } else {
            fail(KitCode::AndLost)
        }
    }
}

pub(super) struct MissingFact;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for MissingFact {
    fn id(&self) -> RuleId {
        MISSING_FACT
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let distribute = term("odrl:distribute");
        let end = Utc::from_millis(1_000_000);
        let until = Until::new(operand("odrl:dateTime"), end);
        let policy = Policy::nothing().permit(Permission::of(
            LicenseRule::on(distribute.clone()).when(until),
        ));
        let table = PolicyTable::new().with_row(key("LicenseRef-kit-dated"), policy);
        let dated = named("LicenseRef-kit-dated", &table);
        let base = fixture.context().clone();
        let unknown = dated.may(&distribute, &base);
        let before = dated.may(&distribute, &base.clone().at(Utc::from_millis(1)));
        let after = dated.may(&distribute, &base.at(Utc::from_millis(2_000_000)));
        let right = matches!(unknown, Ruling::NotYet(_))
            && matches!(before, Ruling::Yes(_))
            && matches!(after, Ruling::No(_));
        if right {
            Verdict::Pass
        } else {
            fail(KitCode::MissingFactOpened)
        }
    }
}
