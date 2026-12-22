//! The rows about export: L8 and L9.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_types_conformance::{Cx, Need, Rule, RuleId, Verdict};

use super::facts::{actions, claim, duty_facts, named, term};
use super::parse_rows::fail;
use super::{Fixture, KitCode};
use crate::{
    License, LicenseKey, Override, Permission, Policy, PolicyTable, Reach, Rule as LicenseRule,
};

/// L8: containment is sound: an accepted export never grants more, nor keeps fewer duties, than its source.
pub const CONTAINMENT: RuleId = RuleId::new("license.containment");
/// L9: a personal override never reaches the export path (unless its claim says it travels).
pub const OVERRIDE: RuleId = RuleId::new("license.override");

pub(super) struct Containment;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Containment {
    fn id(&self) -> RuleId {
        CONTAINMENT
    }

    async fn check(&self, fixture: &mut F, cx: &Cx) -> Verdict {
        let around = fixture.context();
        let all: Vec<License> = duty_facts()
            .iter()
            .filter(|(text, _)| {
                LicenseKey::parse(text).is_ok_and(|k| fixture.table().policy(&k).is_some())
            })
            .map(|(text, _)| named(text, fixture.table()))
            .collect();
        if all.len() < 2 {
            return cx.missing(Need::new("table.two-known-licenses"));
        }
        for source in &all {
            for chosen in &all {
                let accepted = License::accepts_export(std::slice::from_ref(source), chosen);
                let same = std::ptr::eq(source, chosen);
                if same && !matches!(accepted, Ruling::Yes(_)) {
                    return fail(KitCode::ExportLooser);
                }
                if !matches!(accepted, Ruling::Yes(_)) {
                    continue;
                }
                for action in actions() {
                    let Some(wider) = chosen.may(&action, around).granted() else {
                        continue;
                    };
                    let Some(narrow) = source.may(&action, around).granted() else {
                        return fail(KitCode::ExportLooser);
                    };
                    if !narrow.duties().iter().all(|d| wider.duties().contains(d)) {
                        return fail(KitCode::ExportLooser);
                    }
                }
            }
        }
        if let (Some(by), Some(zero)) = (named_in(&all, "CC-BY-4.0"), named_in(&all, "CC0-1.0"))
            && matches!(
                License::accepts_export(std::slice::from_ref(by), zero),
                Ruling::Yes(_)
            )
        {
            return fail(KitCode::ExportLooser);
        }
        Verdict::Pass
    }
}

fn named_in<'a>(all: &'a [License], text: &str) -> Option<&'a License> {
    all.iter()
        .find(|l| l.name().is_some_and(|n| n.as_str() == text))
}

pub(super) struct Overrides;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Overrides {
    fn id(&self) -> RuleId {
        OVERRIDE
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let distribute = term("odrl:distribute");
        let closed = PolicyTable::new();
        let open = PolicyTable::new().with_row(
            LicenseKey::parse("LicenseRef-kit-open").expect("a license"),
            Policy::nothing().permit(Permission::of(LicenseRule::on(distribute.clone()))),
        );
        let around = fixture.context();
        let grant = |reach| {
            Override::new(
                claim(),
                around.actor().clone(),
                vec![distribute.clone()],
                reach,
            )
        };
        let source = |reach| License::unstated(claim(), &closed).with_override(grant(reach));
        let wanted = named("LicenseRef-kit-open", &open);
        let personal = source(Reach::Personal);
        let own = matches!(personal.may(&distribute, around), Ruling::Yes(_));
        let stays = matches!(
            License::accepts_export(std::slice::from_ref(&personal), &wanted),
            Ruling::No(_)
        );
        let travels = matches!(
            License::accepts_export(&[source(Reach::PassedOn)], &wanted),
            Ruling::Yes(_)
        );
        if own && stays && travels {
            Verdict::Pass
        } else {
            fail(KitCode::OverrideTravelled)
        }
    }
}
