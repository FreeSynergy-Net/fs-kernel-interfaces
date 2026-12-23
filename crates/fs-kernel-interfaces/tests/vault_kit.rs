//! The vault access kit against the fake, and the plain values around it.
//! Pattern: none (tests).
#![cfg(feature = "conformance")]

use fs_kernel_interfaces::vault::conformance::{FakeFixture, run_vault_access_conformance};
use fs_kernel_interfaces::vault::{
    AccessKinds, AccessName, FieldName, Purpose, StampWindow, VaultReason, VaultSettings,
    VaultSettingsProblem,
};
use fs_kernel_types::CheckedName;

#[test]
fn the_fake_passes_every_row() {
    let report = run_vault_access_conformance(&FakeFixture::default());
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 30,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
}

#[test]
fn a_purpose_is_a_naming_contract() {
    for good in ["deploy.broadcast-start", "login", "a.b.c"] {
        assert!(Purpose::parse(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "A",
        "a.b.c.d",
        "deploy..x",
        "9a",
        "a_b",
        "0123456789abcdef0123",
        &"a".repeat(65),
    ] {
        assert!(Purpose::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn a_spec_is_parsed_once_and_an_unknown_kind_is_refused() {
    let kinds = AccessKinds::standard(VaultSettings::standard());
    let field = kinds
        .parse_spec("person-field", "fs-vaults", "vault-list")
        .expect("a field");
    assert_eq!(
        field.name().map(AccessName::as_str),
        Some("field:fs-vaults/vault-list")
    );
    let runner = kinds
        .parse_spec("runner", "fs-module-broadcast", "")
        .expect("a runner");
    assert_eq!(
        runner.name().map(AccessName::as_str),
        Some("runner:fs-module-broadcast")
    );
    for (kind, package, part) in [
        ("none", "a", ""),
        ("", "a", ""),
        ("runner", "9bad", ""),
        ("person-field", "a", ""),
        ("runner", "a", "x"),
    ] {
        assert!(
            kinds.parse_spec(kind, package, part).is_err(),
            "{kind} {package} {part}"
        );
    }
    let refusal = kinds.parse_spec("hacker", "a", "").expect_err("refused");
    assert_eq!(refusal.reason(), VaultReason::NoAccess);
}

#[test]
fn an_access_name_is_a_door_name_never_a_path() {
    for bad in [
        "program:python3",
        "/usr/bin/python3",
        "runner:",
        "field:fs-vaults",
        "runner:/bin/sh",
        "field:a/B",
    ] {
        assert!(AccessName::parse(bad).is_err(), "{bad}");
    }
    assert!(FieldName::parse("stream-key").is_ok());
}

#[test]
fn the_defaults_are_data_and_the_window_has_a_ceiling() {
    let settings = VaultSettings::standard();
    assert_eq!(settings.management_package().as_str(), "fs-vaults");
    assert_eq!(settings.window().length().as_secs(), 30);
    assert_eq!(StampWindow::seconds(10_000_000).length().as_secs(), 300);
    assert_eq!(StampWindow::seconds(0).length().as_secs(), 1);
    assert_eq!(
        VaultSettings::read("management-package = \"fs-vaults\"").unwrap_err(),
        VaultSettingsProblem::StampWindowSeconds
    );
    assert_eq!(
        VaultSettings::read("not toml [").unwrap_err(),
        VaultSettingsProblem::NotToml
    );
    assert_eq!(
        VaultSettings::read("stamp-window-seconds = 3").unwrap_err(),
        VaultSettingsProblem::ManagementPackage
    );
}
