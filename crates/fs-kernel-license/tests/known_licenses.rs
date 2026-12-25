//! The table of known licenses (LC-2): it keeps the standard, every column is stated, and a file that does not read gives
//! no rows at all.

mod common;

use common::{Bench, around, key, now, person, term};
use fs_kernel_license::kit::{KitCode, LicenseSuite, Options, run};
use fs_kernel_license::{
    Claim, KnownLicenses, KnownPolicies, License, LicenseName, Provenance, StatedBy,
};
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::{Prose, Utc};

fn row(id: &str) -> String {
    format!(
        "[[license]]\nid = \"{id}\"\nsource = \"https://example.org/x\"\nread_on = \"2026-12-25\"\nreproduce = true\ndistribute = true\nderive = true\ncommercialize = true\nkeep_private = true\nduties = [\"attribution\"]\n"
    )
}

fn claim() -> Claim {
    Claim::new(
        Provenance::made_by_me(),
        StatedBy::TheSource,
        Utc::from_millis(0),
        Prose::default(),
    )
}

fn license(text: &str, table: &dyn KnownPolicies) -> License {
    License::named(LicenseName::parse(text).expect("a name"), claim(), table)
}

fn allowed(text: &str, table: &dyn KnownPolicies, action: &str) -> bool {
    license(text, table)
        .may(&term(action), &around())
        .granted()
        .is_some()
}

#[test]
fn the_bundled_table_reads_and_passes_every_row_of_the_kit() {
    let table = KnownLicenses::bundled();
    assert_eq!(table.problem(), None);
    assert_eq!(table.len(), 12);
    let mut bench = Bench {
        table: table.clone(),
        context: around(),
    };
    let report = now(run(&LicenseSuite, &mut bench, &Options::default()));
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert_eq!(report.skipped.len(), 0);
}

#[test]
fn an_id_without_a_row_is_denied_in_everything() {
    let table = KnownLicenses::bundled();
    assert!(table.policy(&key("GPL-3.0-only")).is_none());
    for action in [
        "odrl:reproduce",
        "odrl:distribute",
        "odrl:derive",
        "odrl:commercialize",
        "fs:keep-private",
    ] {
        assert!(!allowed("GPL-3.0-only", &table, action), "{action}");
    }
}

#[test]
fn unstated_permits_only_keeping_private() {
    let table = KnownLicenses::bundled();
    let unstated = License::unstated(claim(), &table);
    for action in [
        "odrl:reproduce",
        "odrl:distribute",
        "odrl:derive",
        "odrl:commercialize",
    ] {
        assert!(
            unstated.may(&term(action), &around()).granted().is_none(),
            "{action}"
        );
    }
    assert!(
        unstated
            .may(&term("fs:keep-private"), &around())
            .granted()
            .is_some()
    );
}

fn allowed_for(text: &str, table: &dyn KnownPolicies, action: &str, purpose: Option<&str>) -> bool {
    let around = purpose.map_or_else(around, |p| around().for_purpose(term(p)));
    license(text, table)
        .may(&term(action), &around)
        .granted()
        .is_some()
}

#[test]
fn the_restricted_licenses_say_no_where_their_text_does() {
    let table = KnownLicenses::bundled();
    assert!(allowed_for(
        "CC-BY-NC-4.0",
        &table,
        "odrl:derive",
        Some("fs:research")
    ));
    assert!(!allowed_for(
        "CC-BY-NC-4.0",
        &table,
        "odrl:commercialize",
        Some("fs:research")
    ));
    assert!(allowed("CC-BY-ND-4.0", &table, "odrl:distribute"));
    assert!(!allowed("CC-BY-ND-4.0", &table, "odrl:derive"));
}

#[test]
fn a_non_commercial_license_is_denied_in_a_commercial_use_and_not_yet_without_a_purpose() {
    let table = KnownLicenses::bundled();
    for action in ["odrl:reproduce", "odrl:distribute", "odrl:derive"] {
        assert!(
            !allowed_for("CC-BY-NC-4.0", &table, action, Some("fs:commercial")),
            "{action}"
        );
        assert!(
            !allowed_for("CC-BY-NC-4.0", &table, action, None),
            "{action}: no purpose is not-yet, never yes"
        );
    }
    // A license without the restriction answers in a commercial use too.
    assert!(allowed_for(
        "MIT",
        &table,
        "odrl:distribute",
        Some("fs:commercial")
    ));
}

#[test]
fn a_license_that_may_reproduce_may_keep_a_private_copy() {
    let table = KnownLicenses::bundled();
    for text in ["MIT", "CC0-1.0", "CC-BY-SA-3.0", "CC-BY-NC-4.0", "ODbL-1.0"] {
        assert!(
            allowed_for(text, &table, "fs:keep-private", Some("fs:research")),
            "{text}"
        );
    }
    assert!(!allowed("GPL-3.0-only", &table, "fs:keep-private"));
}

#[test]
fn keeping_private_carries_no_duty() {
    let table = KnownLicenses::bundled();
    let answer = license("MIT", &table).may(&term("fs:keep-private"), &around());
    assert_eq!(answer.granted().expect("a yes").duties(), []);
}

#[test]
fn share_alike_and_attribution_come_with_the_yes() {
    let table = KnownLicenses::bundled();
    for (text, share) in [
        ("CC-BY-SA-3.0", true),
        ("CC-BY-SA-4.0", true),
        ("ODbL-1.0", true),
        ("MIT", false),
        ("CC0-1.0", false),
    ] {
        let answer = license(text, &table).may(&term("odrl:derive"), &around());
        let granted = answer.granted().expect("a yes");
        let has = |d: &str| granted.duties().iter().any(|x| x.kind() == &term(d));
        assert_eq!(has("odrl:shareAlike"), share, "{text}");
        assert_eq!(has("odrl:attribute"), text != "CC0-1.0", "{text}");
    }
}

#[test]
fn versions_are_separate_rows() {
    let table = KnownLicenses::bundled();
    assert!(table.policy(&key("CC-BY-SA-3.0")).is_some());
    assert!(table.policy(&key("CC-BY-SA-4.0")).is_some());
    assert!(table.policy(&key("CC-BY-SA-2.0")).is_none());
    let three = table.source_of(&key("CC-BY-SA-3.0")).expect("a source");
    assert!(
        three
            .source()
            .starts_with("https://creativecommons.org/licenses/by-sa/3.0")
    );
    assert_eq!(three.read_on(), "2026-12-25");
}

#[test]
fn every_row_has_a_source_and_a_day() {
    let table = KnownLicenses::bundled();
    for id in [
        "MIT",
        "ISC",
        "Apache-2.0",
        "CC0-1.0",
        "CC-BY-4.0",
        "Unicode-3.0",
        "ODbL-1.0",
        "CC-BY-NC-4.0",
        "CC-BY-ND-4.0",
        "LicenseRef-fs-unstated",
    ] {
        let source = table.source_of(&key(id)).expect(id);
        assert!(
            source.source().starts_with("https://") || source.source().starts_with("own: "),
            "{id}"
        );
        assert_eq!(source.read_on().len(), 10, "{id}");
    }
}

#[test]
fn the_kit_flags_a_table_that_lost_a_duty() {
    let text = row("CC-BY-4.0").replace("duties = [\"attribution\"]", "duties = []");
    let table = KnownLicenses::from_text(&text);
    let mut bench = Bench {
        table,
        context: around(),
    };
    let report = now(run(&LicenseSuite, &mut bench, &Options::default()));
    let duties = report
        .failures
        .iter()
        .find(|f| f.rule == fs_kernel_license::kit::DUTIES);
    assert_eq!(
        duties.map(|f| f.code.name),
        Some(KitCode::WrongYes.as_str())
    );
    let _ = person("unused");
}

#[test]
fn apache_asks_for_the_notice_file_and_marking_changes_besides_attribution() {
    let table = KnownLicenses::bundled();
    let answer = license("Apache-2.0", &table).may(&term("odrl:distribute"), &around());
    let granted = answer.granted().expect("a yes");
    for word in ["odrl:attribute", "fs:notice-file", "fs:mark-changes"] {
        assert!(
            granted.duties().iter().any(|d| d.kind() == &term(word)),
            "{word}"
        );
    }
    assert!(
        !granted
            .duties()
            .iter()
            .any(|d| d.kind() == &term("odrl:shareAlike"))
    );
}
