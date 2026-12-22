//! Export by containment: never looser than a source; overrides stay with their person.

mod common;

use common::{around, claim, duty, key, operand, permitting, person, six, term, with};
use fs_kernel_decision::{Ruling, Why};
use fs_kernel_license::{
    Basis, Excess, License, LicenseName, Loosening, Override, Permission, Policy, PolicyTable,
    Purpose, Reach, Rule, Until,
};
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::CheckedName;

fn license(text: &str, table: &PolicyTable) -> License {
    License::named(LicenseName::parse(text).expect("a license"), claim(), table)
}

fn accepts(
    source: &License,
    chosen: &License,
) -> Ruling<fs_kernel_license::Accepted, fs_kernel_license::Looser> {
    License::accepts_export(std::slice::from_ref(source), chosen)
}

#[test]
fn a_license_is_accepted_for_its_own_export() {
    let table = six();
    for text in ["CC0-1.0", "MIT", "CC-BY-4.0", "CC-BY-SA-4.0", "ODbL-1.0"] {
        let one = license(text, &table);
        assert!(matches!(accepts(&one, &one), Ruling::Yes(_)), "{text}");
    }
}

#[test]
fn an_export_may_add_duties_but_never_drop_one() {
    let table = six();
    let (by, zero, sa) = (
        license("CC-BY-4.0", &table),
        license("CC0-1.0", &table),
        license("CC-BY-SA-4.0", &table),
    );
    assert!(matches!(accepts(&zero, &by), Ruling::Yes(_)));
    assert!(matches!(accepts(&by, &sa), Ruling::Yes(_)));
    let Ruling::No(looser) = accepts(&by, &zero) else {
        panic!("a no")
    };
    assert_eq!(
        looser.excess().how(),
        &Loosening::DropsDuty(duty("odrl:attribute"))
    );
    assert_eq!(looser.source(), &Basis::License(by.name().cloned()));
    assert_eq!(looser.code().as_str(), "license.looser");
    assert!(matches!(accepts(&sa, &by), Ruling::No(_)));
}

#[test]
fn an_export_may_not_grant_what_a_source_does_not() {
    let few = Policy::nothing().permit(Permission::of(Rule::on(term("odrl:reproduce"))));
    let table = with(six(), "LicenseRef-few", few);
    let (source, wide) = (
        license("LicenseRef-few", &table),
        license("CC0-1.0", &table),
    );
    let Ruling::No(looser) = accepts(&source, &wide) else {
        panic!("a no")
    };
    assert_eq!(looser.excess().how(), &Loosening::Grants);
    assert!(matches!(accepts(&wide, &source), Ruling::Yes(_)));
}

#[test]
fn an_export_may_not_grant_what_a_source_prohibits() {
    let nc = permitting(&[]).prohibit(Rule::on(term("odrl:commercialize")));
    let table = with(six(), "LicenseRef-nc", nc);
    let source = license("LicenseRef-nc", &table);
    let open = license("CC0-1.0", &table);
    assert!(matches!(accepts(&source, &open), Ruling::No(_)));
}

#[test]
fn a_dropped_or_widened_constraint_is_looser_and_constraints_of_other_kinds_are_not_yet() {
    let rule = |until: i64| {
        Rule::on(term("odrl:distribute")).when(Until::new(
            operand("odrl:dateTime"),
            Utc::from_millis(until),
        ))
    };
    let table = PolicyTable::new()
        .with_row(
            key("LicenseRef-short"),
            Policy::nothing().permit(Permission::of(rule(100))),
        )
        .with_row(
            key("LicenseRef-long"),
            Policy::nothing().permit(Permission::of(rule(900))),
        )
        .with_row(
            key("LicenseRef-free"),
            Policy::nothing().permit(Permission::of(Rule::on(term("odrl:distribute")))),
        )
        .with_row(
            key("LicenseRef-purpose"),
            Policy::nothing().permit(Permission::of(Rule::on(term("odrl:distribute")).when(
                Purpose::any_of(operand("odrl:purpose"), vec![term("dpv:Research")]),
            ))),
        );
    let (short, long, free, purpose) = (
        license("LicenseRef-short", &table),
        license("LicenseRef-long", &table),
        license("LicenseRef-free", &table),
        license("LicenseRef-purpose", &table),
    );
    assert!(matches!(accepts(&long, &short), Ruling::Yes(_)));
    assert!(matches!(accepts(&short, &long), Ruling::No(_)));
    let Ruling::No(looser) = accepts(&short, &free) else {
        panic!("a no")
    };
    assert_eq!(
        looser.excess(),
        &Excess::on(
            term("odrl:distribute"),
            Loosening::Loosens(operand("odrl:dateTime"))
        )
    );
    assert!(matches!(accepts(&short, &purpose), Ruling::NotYet(_)));
    assert!(matches!(accepts(&purpose, &short), Ruling::NotYet(_)));
}

#[test]
fn an_or_without_a_recorded_choice_makes_the_export_not_yet() {
    let table = six();
    let either = license("MIT OR CC0-1.0", &table);
    let mit = license("MIT", &table);
    assert!(matches!(accepts(&either, &mit), Ruling::NotYet(_)));
    assert!(matches!(accepts(&mit, &either), Ruling::NotYet(_)));
    assert!(matches!(
        License::proposed_export(&[either]),
        Ruling::NotYet(_)
    ));
}

#[test]
fn no_source_means_no_say() {
    let mit = license("MIT", &six());
    assert!(matches!(
        License::accepts_export(&[], &mit),
        Ruling::Nothing
    ));
    assert!(matches!(License::proposed_export(&[]), Ruling::Nothing));
}

#[test]
fn the_proposed_export_of_several_sources_carries_all_their_duties_and_is_accepted() {
    let table = six();
    let sources = [
        license("CC0-1.0", &table),
        license("MIT", &table),
        license("CC-BY-SA-4.0", &table),
    ];
    let Ruling::Yes(joined) = License::proposed_export(&sources) else {
        panic!("a yes")
    };
    let duties = joined
        .may(&term("odrl:distribute"), &around())
        .granted()
        .expect("a yes");
    assert_eq!(
        duties.duties(),
        [duty("odrl:attribute"), duty("odrl:shareAlike")]
    );
    assert!(matches!(
        License::accepts_export(&sources, &joined),
        Ruling::Yes(_)
    ));
    assert!(matches!(
        License::accepts_export(&sources, &license("MIT", &table)),
        Ruling::No(_)
    ));
}

#[test]
fn sources_that_share_no_action_are_a_conflict() {
    let a = Policy::nothing().permit(Permission::of(Rule::on(term("odrl:reproduce"))));
    let b = Policy::nothing().permit(Permission::of(Rule::on(term("odrl:derive"))));
    let table = PolicyTable::new()
        .with_row(key("LicenseRef-a"), a)
        .with_row(key("LicenseRef-b"), b);
    let sources = [
        license("LicenseRef-a", &table),
        license("LicenseRef-b", &table),
    ];
    let Ruling::No(conflict) = License::proposed_export(&sources) else {
        panic!("a no")
    };
    assert_eq!(conflict.code().as_str(), "license.conflict");
}

fn closed() -> License {
    License::unstated(claim(), &PolicyTable::new())
}

fn open_table() -> PolicyTable {
    PolicyTable::new().with_row(key("LicenseRef-open"), permitting(&[]))
}

#[test]
fn a_personal_override_lets_its_person_but_never_reaches_an_export() {
    let table = open_table();
    let mine = person("actor");
    let own = Override::new(
        claim(),
        mine.clone(),
        vec![term("odrl:distribute")],
        Reach::Personal,
    );
    let source = closed().with_override(own);
    let Ruling::Yes(granted) = source.may(&term("odrl:distribute"), &around()) else {
        panic!("a yes")
    };
    assert!(matches!(granted.basis(), Basis::Override(_)));
    let someone_else = fs_kernel_license::UseContext::by(person("other"));
    assert!(matches!(
        source.may(&term("odrl:distribute"), &someone_else),
        Ruling::No(_)
    ));
    let wanted = license("LicenseRef-open", &table);
    assert!(matches!(accepts(&source, &wanted), Ruling::No(_)));
}

#[test]
fn an_override_that_says_it_travels_is_part_of_the_export() {
    let table = open_table();
    let travelling = Override::new(claim(), person("actor"), four_actions(), Reach::PassedOn);
    let source = closed().with_override(travelling);
    let wanted = license("LicenseRef-open", &table);
    assert!(matches!(accepts(&source, &wanted), Ruling::Yes(_)));
}

fn four_actions() -> Vec<fs_kernel_license::Action> {
    common::four()
}
