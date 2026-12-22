//! A yes keeps its duties on every path: personal override, passed-on override, several permissions, constrained bans.

mod common;

use common::{around, claim, duty, key, operand, person, six, term, with};
use fs_kernel_decision::Ruling;
use fs_kernel_license::{
    Duty, Excess, License, LicenseName, Loosening, Override, Permission, Policy, PolicyTable,
    Reach, Rule, Until,
};
use fs_kernel_types::Utc;

fn license(text: &str, table: &PolicyTable) -> License {
    License::named(LicenseName::parse(text).expect("a license"), claim(), table)
}

fn mine(reach: Reach) -> Override {
    Override::new(
        claim(),
        person("actor"),
        vec![term("odrl:distribute")],
        reach,
    )
}

fn permit(duty_word: &str) -> Permission {
    Permission::of(Rule::on(term("odrl:distribute"))).with_duty(duty(duty_word))
}

#[test]
fn a_personal_override_keeps_the_duties_of_the_license() {
    let by = license("CC-BY-4.0", &six()).with_override(mine(Reach::Personal));
    let yes = by
        .may(&term("odrl:distribute"), &around())
        .granted()
        .expect("a yes");
    assert_eq!(yes.duties(), [duty("odrl:attribute")]);
}

#[test]
fn an_override_on_an_or_without_choice_carries_the_duties_of_every_alternative() {
    let either = license("MIT OR CC-BY-SA-4.0", &six()).with_override(mine(Reach::Personal));
    let yes = either
        .may(&term("odrl:distribute"), &around())
        .granted()
        .expect("a yes");
    assert_eq!(
        yes.duties(),
        [duty("odrl:attribute"), duty("odrl:shareAlike")]
    );
}

#[test]
fn a_passed_on_override_is_exported_with_the_duties() {
    let table = with(
        six(),
        "LicenseRef-dist",
        Policy::nothing().permit(Permission::of(Rule::on(term("odrl:distribute")))),
    );
    let by = license("CC-BY-4.0", &table).with_override(mine(Reach::PassedOn));
    let bare = license("LicenseRef-dist", &table);
    assert!(matches!(
        License::accepts_export(&[by], &bare),
        Ruling::No(_)
    ));
}

#[test]
fn an_export_keeps_the_duties_of_every_permission_of_the_source() {
    let two = Policy::nothing()
        .permit(permit("odrl:attribute"))
        .permit(permit("odrl:shareAlike"));
    let only = Policy::nothing().permit(permit("odrl:attribute"));
    let table = with(with(six(), "LicenseRef-two", two), "LicenseRef-attr", only);
    let (source, chosen) = (
        license("LicenseRef-two", &table),
        license("LicenseRef-attr", &table),
    );
    let yes = source
        .may(&term("odrl:distribute"), &around())
        .granted()
        .expect("a yes");
    assert_eq!(yes.duties().len(), 2);
    let Ruling::No(looser) = License::accepts_export(&[source], &chosen) else {
        panic!("a no")
    };
    assert_eq!(
        looser.excess(),
        &Excess::on(
            term("odrl:distribute"),
            Loosening::DropsDuty(Duty::of(term("odrl:shareAlike")))
        )
    );
}

#[test]
fn a_source_ban_under_a_constraint_against_a_granting_export_is_not_yet() {
    let sell = term("odrl:commercialize");
    let ban = Rule::on(sell.clone()).when(Until::new(
        operand("odrl:dateTime"),
        Utc::from_millis(1_000),
    ));
    let banned = Policy::nothing()
        .permit(Permission::of(Rule::on(sell.clone())))
        .prohibit(ban);
    let open = Policy::nothing().permit(Permission::of(Rule::on(sell)));
    let table = PolicyTable::new()
        .with_row(key("LicenseRef-banned"), banned)
        .with_row(key("LicenseRef-open"), open);
    let (source, chosen) = (
        license("LicenseRef-banned", &table),
        license("LicenseRef-open", &table),
    );
    assert!(matches!(
        License::accepts_export(&[source], &chosen),
        Ruling::NotYet(_)
    ));
}

#[test]
fn a_yes_names_the_chosen_alternative() {
    let either = license("MIT OR CC0-1.0", &six());
    let chosen = either
        .choose(LicenseName::parse("MIT").expect("a license"))
        .expect("a branch");
    let yes = chosen
        .may(&term("odrl:distribute"), &around())
        .granted()
        .expect("a yes");
    assert_eq!(
        yes.basis(),
        &fs_kernel_license::Basis::License(Some(LicenseName::parse("MIT").expect("a license")))
    );
}
