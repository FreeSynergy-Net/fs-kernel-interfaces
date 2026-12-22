//! What each license lets someone do, with its duties; unstated is not allowed; `OR`, `AND`, `WITH`.

mod common;

use common::{around, claim, duty, four, key, operand, permitting, six, term, with};
use fs_kernel_decision::{NeedKey, Needed, Ruling, Why};
use fs_kernel_license::{
    Basis, Denial, Duty, KnownPolicies, License, LicenseName, LicenseProblem, NoTable, Permission,
    Policy, PolicyTable, Rule, Until,
};
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::CheckedName;

fn name(text: &str) -> LicenseName {
    LicenseName::parse(text).expect("a license")
}

fn license(text: &str, table: &dyn KnownPolicies) -> License {
    License::named(name(text), claim(), table)
}

fn duties_of(ruling: Ruling<fs_kernel_license::Granted, fs_kernel_license::Denied>) -> Vec<Duty> {
    ruling.granted().expect("a yes").duties().to_vec()
}

#[test]
fn cc0_and_the_permissive_licenses_say_yes_each_with_its_duty() {
    let table = six();
    let attribute = duty("odrl:attribute");
    let share = duty("odrl:shareAlike");
    let cases = [
        ("CC0-1.0", vec![]),
        ("MIT", vec![attribute.clone()]),
        ("Apache-2.0", vec![attribute.clone()]),
        ("CC-BY-4.0", vec![attribute.clone()]),
        ("CC-BY-SA-4.0", vec![attribute.clone(), share.clone()]),
        ("ODbL-1.0", vec![attribute, share]),
    ];
    for (text, expected) in cases {
        let answer = license(text, &table).may(&term("odrl:distribute"), &around());
        assert_eq!(duties_of(answer), expected, "{text}");
    }
}

#[test]
fn a_yes_names_what_it_stands_on() {
    let table = six();
    let yes = license("MIT", &table).may(&term("odrl:distribute"), &around());
    assert_eq!(
        yes.granted().map(|g| g.basis().clone()),
        Some(Basis::License(Some(name("MIT"))))
    );
}

#[test]
fn what_is_not_stated_is_not_allowed() {
    let table = six();
    let denied = license("MIT", &table).may(&term("odrl:play"), &around());
    let Ruling::No(no) = denied else {
        panic!("a no")
    };
    assert_eq!(no.denial(), Denial::NotPermitted);
    assert_eq!(no.code().as_str(), "license.not-permitted");
}

#[test]
fn a_prohibition_beats_a_permission() {
    let policy = permitting(&[]).prohibit(Rule::on(term("odrl:commercialize")));
    let table = PolicyTable::new().with_row(key("LicenseRef-nc"), policy);
    let nc = license("LicenseRef-nc", &table);
    let Ruling::No(no) = nc.may(&term("odrl:commercialize"), &around()) else {
        panic!("a no")
    };
    assert_eq!(no.denial(), Denial::Prohibited);
    assert!(
        nc.may(&term("odrl:distribute"), &around())
            .granted()
            .is_some()
    );
}

#[test]
fn an_unstated_license_permits_only_keeping_it_private() {
    let table = six();
    let unstated = License::unstated(claim(), &table);
    for action in four() {
        assert!(unstated.may(&action, &around()).granted().is_none());
    }
    assert!(
        unstated
            .may(&term("fs:keep-private"), &around())
            .granted()
            .is_some()
    );
}

#[test]
fn with_no_table_loaded_everything_is_denied() {
    let unstated = License::unstated(claim(), &NoTable);
    let mit = license("MIT", &NoTable);
    for action in four().into_iter().chain([term("fs:keep-private")]) {
        assert!(matches!(unstated.may(&action, &around()), Ruling::No(_)));
        assert!(matches!(mit.may(&action, &around()), Ruling::No(_)));
    }
}

#[test]
fn a_license_the_table_does_not_know_allows_nothing() {
    let unknown = license("GPL-3.0-only", &six());
    assert!(matches!(
        unknown.may(&term("odrl:distribute"), &around()),
        Ruling::No(_)
    ));
}

#[test]
fn or_without_a_recorded_choice_is_not_yet_and_the_choice_answers() {
    let table = six();
    let either = license("MIT OR CC0-1.0", &table);
    let Ruling::NotYet(pending) = either.may(&term("odrl:distribute"), &around()) else {
        panic!("a not-yet")
    };
    let waits = Needed::of(NeedKey::parse("license.choice").expect("a key"));
    assert_eq!(pending.wake().1, [waits]);
    let mit = either.clone().choose(name("MIT")).expect("an alternative");
    assert_eq!(
        duties_of(mit.may(&term("odrl:distribute"), &around())),
        vec![duty("odrl:attribute")]
    );
    let zero = either.choose(name("CC0-1.0")).expect("an alternative");
    assert_eq!(
        duties_of(zero.may(&term("odrl:distribute"), &around())),
        vec![]
    );
}

#[test]
fn a_choice_outside_the_expression_is_refused() {
    let either = license("MIT OR CC0-1.0", &six());
    assert_eq!(
        either.clone().choose(name("Apache-2.0")).err(),
        Some(LicenseProblem::NotAnAlternative)
    );
    assert_eq!(
        either.choose(name("MIT OR CC0-1.0")).err(),
        Some(LicenseProblem::NotAnAlternative)
    );
}

#[test]
fn and_carries_the_duties_of_both() {
    let both = license("CC-BY-SA-4.0 AND Apache-2.0", &six());
    let duties = duties_of(both.may(&term("odrl:distribute"), &around()));
    assert_eq!(
        duties,
        vec![duty("odrl:attribute"), duty("odrl:shareAlike")]
    );
}

#[test]
fn and_allows_only_what_both_allow() {
    let few = Policy::nothing().permit(Permission::of(Rule::on(term("odrl:reproduce"))));
    let table = with(six(), "LicenseRef-few", few);
    let both = license("MIT AND LicenseRef-few", &table);
    assert!(
        both.may(&term("odrl:reproduce"), &around())
            .granted()
            .is_some()
    );
    assert!(
        both.may(&term("odrl:distribute"), &around())
            .granted()
            .is_none()
    );
}

#[test]
fn an_exception_reads_its_own_row_else_the_stricter_license_alone() {
    let delta = permitting(&["odrl:attribute", "odrl:inform"]);
    let table = with(six(), "GPL-2.0-only", permitting(&["odrl:shareAlike"]));
    let plain = license("GPL-2.0-only WITH Classpath-exception-2.0", &table);
    assert_eq!(
        duties_of(plain.may(&term("odrl:distribute"), &around())),
        vec![duty("odrl:shareAlike")]
    );
    let table = with(table, "GPL-2.0-only WITH Classpath-exception-2.0", delta);
    let with_row = license("GPL-2.0-only WITH Classpath-exception-2.0", &table);
    assert_eq!(
        duties_of(with_row.may(&term("odrl:distribute"), &around())),
        vec![duty("odrl:attribute"), duty("odrl:inform")]
    );
}

#[test]
fn a_constraint_that_needs_a_missing_fact_is_not_yet_never_yes() {
    let end = Utc::from_millis(1_000);
    let rule = Rule::on(term("odrl:distribute")).when(Until::new(operand("odrl:dateTime"), end));
    let table = PolicyTable::new().with_row(
        key("LicenseRef-dated"),
        Policy::nothing().permit(Permission::of(rule)),
    );
    let dated = license("LicenseRef-dated", &table);
    let action = term("odrl:distribute");
    assert!(matches!(dated.may(&action, &around()), Ruling::NotYet(_)));
    assert!(matches!(
        dated.may(&action, &around().at(Utc::from_millis(5))),
        Ruling::Yes(_)
    ));
    assert!(matches!(
        dated.may(&action, &around().at(Utc::from_millis(5_000))),
        Ruling::No(_)
    ));
}

#[test]
fn the_same_ask_gives_the_same_answer() {
    let mit = license("MIT", &six());
    let action = term("odrl:distribute");
    assert_eq!(mit.may(&action, &around()), mit.may(&action, &around()));
}

#[test]
fn words_of_the_vocabulary_are_checked() {
    for bad in [
        "distribute",
        "odrl:",
        ":x",
        "Odrl:x",
        "odrl:9x",
        "odrl:a b",
        "",
    ] {
        assert!(fs_kernel_license::Term::parse(bad).is_err(), "{bad:?}");
    }
    assert!(fs_kernel_license::Term::parse("fs:keep-private").is_ok());
}
