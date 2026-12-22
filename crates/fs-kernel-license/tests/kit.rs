//! The kit over a table that keeps the standard and over tables that each break one row.

mod common;

use common::{Bench, around, key, now, permitting, six, with};
use fs_kernel_license::kit::{self, KitCode, LicenseSuite, Options, Report, RuleId, run};
use fs_kernel_license::{KnownPolicies, NoTable, Permission, Policy, Rule};
use fs_kernel_types::coded::ErrorCode;

fn report(table: impl KnownPolicies) -> Report {
    let mut bench = Bench {
        table,
        context: around(),
    };
    now(run(&LicenseSuite, &mut bench, &Options::default()))
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn a_table_that_keeps_the_standard_passes_every_row() {
    let report = report(six());
    assert_eq!(failed(&report), []);
    assert_eq!(report.skipped.len(), 0);
    assert_eq!(report.checked, 13);
}

#[test]
fn a_yes_without_the_attribution_duty_of_cc_by_is_a_wrong_yes_and_caught() {
    let report = report(with(six(), "CC-BY-4.0", permitting(&[])));
    assert!(failed(&report).contains(&kit::DUTIES));
    let duties = report.failures.iter().find(|f| f.rule == kit::DUTIES);
    assert_eq!(
        duties.map(|f| f.code.name),
        Some(KitCode::WrongYes.as_str())
    );
}

#[test]
fn a_share_alike_license_that_drops_its_duty_is_caught_too() {
    let thin = permitting(&["odrl:attribute"]);
    for name in ["CC-BY-SA-4.0", "ODbL-1.0"] {
        let report = report(with(six(), name, thin.clone()));
        assert!(failed(&report).contains(&kit::DUTIES), "{name}");
    }
}

#[test]
fn a_cc_by_that_exports_as_cc0_is_caught_by_containment() {
    let report = report(with(six(), "CC-BY-4.0", permitting(&[])));
    assert!(failed(&report).contains(&kit::CONTAINMENT));
}

#[test]
fn an_unstated_row_that_permits_more_than_keeping_private_is_caught() {
    let wide = Policy::nothing()
        .permit(Permission::of(Rule::on(common::term("fs:keep-private"))))
        .permit(Permission::of(Rule::on(common::term("odrl:distribute"))));
    let report = report(with(six(), "LicenseRef-fs-unstated", wide));
    assert_eq!(failed(&report), [kit::UNSTATED]);
}

#[test]
fn an_unstated_row_that_does_not_permit_keeping_private_is_caught() {
    let table = six().with_row(key("LicenseRef-fs-unstated"), Policy::nothing());
    assert_eq!(failed(&report(table)), [kit::UNSTATED]);
}

#[test]
fn a_table_that_knows_no_license_fails_what_needs_rows_and_is_not_partial() {
    let report = report(NoTable);
    let rows = failed(&report);
    for needing in [kit::CHOICE, kit::DUTIES, kit::CONTAINMENT] {
        assert!(rows.contains(&needing));
    }
    assert!(
        report
            .failures
            .iter()
            .all(|f| f.code.name == "capability-missing")
    );
}

#[test]
fn the_codes_are_listed_once_each() {
    let mut names: Vec<&str> = KitCode::ALL.iter().map(|code| code.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 13);
}
