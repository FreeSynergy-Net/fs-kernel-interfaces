//! The rows that build their own rows to test export: L12 and L13.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_types::Utc;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::facts::{claim, named, operand, term};
use super::parse_rows::fail;
use super::{Fixture, KitCode};
use crate::{
    Duty, License, LicenseKey, Override, Permission, Policy, PolicyTable, Reach,
    Rule as LicenseRule, Until,
};

/// L12: an export keeps the duties of EVERY permission of its source, and of a passed-on override.
pub const EXPORT_DUTIES: RuleId = RuleId::new("license.export-duties");
/// L13: a source prohibition under a constraint is not passed over: an export granting the action is a not-yet.
pub const PROHIBITION: RuleId = RuleId::new("license.prohibition");

fn key(text: &str) -> LicenseKey {
    LicenseKey::parse(text).expect("a license")
}

fn accepted(sources: &[License], chosen: &License) -> bool {
    matches!(License::accepts_export(sources, chosen), Ruling::Yes(_))
}

pub(super) struct ExportDuties;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for ExportDuties {
    fn id(&self) -> RuleId {
        EXPORT_DUTIES
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let distribute = term("odrl:distribute");
        let (attribute, share) = (
            Duty::of(term("odrl:attribute")),
            Duty::of(term("odrl:shareAlike")),
        );
        let permit = |d| Permission::of(LicenseRule::on(distribute.clone())).with_duty(d);
        let table = PolicyTable::new()
            .with_row(
                key("LicenseRef-kit-two"),
                Policy::nothing()
                    .permit(permit(attribute.clone()))
                    .permit(permit(share.clone())),
            )
            .with_row(
                key("LicenseRef-kit-attr"),
                Policy::nothing().permit(permit(attribute.clone())),
            )
            .with_row(
                key("LicenseRef-kit-both"),
                Policy::nothing().permit(permit(attribute.clone()).with_duty(share)),
            )
            .with_row(
                key("LicenseRef-kit-free"),
                Policy::nothing().permit(Permission::of(LicenseRule::on(distribute.clone()))),
            );
        let two = named("LicenseRef-kit-two", &table);
        let keeps_all = accepted(
            std::slice::from_ref(&two),
            &named("LicenseRef-kit-both", &table),
        );
        let keeps_one = accepted(
            std::slice::from_ref(&two),
            &named("LicenseRef-kit-attr", &table),
        );
        let by = named("LicenseRef-kit-attr", &table);
        let travelling = by.with_override(Override::new(
            claim(),
            fixture.context().actor().clone(),
            vec![distribute],
            Reach::PassedOn,
        ));
        let free = named("LicenseRef-kit-free", &table);
        let overridden = accepted(&[travelling], &free);
        if keeps_all && !keeps_one && !overridden {
            Verdict::Pass
        } else {
            fail(KitCode::ExportDropsDuty)
        }
    }
}

pub(super) struct Prohibition;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Prohibition {
    fn id(&self) -> RuleId {
        PROHIBITION
    }

    async fn check(&self, _: &mut F, _: &Cx) -> Verdict {
        let resale = term("odrl:commercialize");
        let until = Until::new(operand("odrl:dateTime"), Utc::from_millis(1_000));
        let banned = Policy::nothing()
            .permit(Permission::of(LicenseRule::on(resale.clone())))
            .prohibit(LicenseRule::on(resale.clone()).when(until));
        let open = Policy::nothing().permit(Permission::of(LicenseRule::on(resale)));
        let table = PolicyTable::new()
            .with_row(key("LicenseRef-kit-banned"), banned)
            .with_row(key("LicenseRef-kit-open"), open);
        let source = named("LicenseRef-kit-banned", &table);
        let chosen = named("LicenseRef-kit-open", &table);
        match License::accepts_export(&[source], &chosen) {
            Ruling::NotYet(_) => Verdict::Pass,
            _ => fail(KitCode::ProhibitionPassedOver),
        }
    }
}
