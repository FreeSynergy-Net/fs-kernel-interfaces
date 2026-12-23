//! Pattern: Conformance suite (consumer) - the names are parsed once, the shipped profile data is valid.

use fs_kernel_os::{DistroProfiles, FACT_ID, FamilyName, PackageSystemName, SessionPerson};
use fs_kernel_types::contract_name::CheckedName;

#[test]
fn a_family_name_is_one_to_sixty_four_of_plain_characters() {
    for good in ["os", "unix", "linux-fedora", "windows", "a"] {
        assert!(FamilyName::parse(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "Linux",
        "-linux",
        "linux_fedora",
        "linux fedora",
        &"a".repeat(65),
    ] {
        assert!(FamilyName::parse(bad).is_err(), "{bad}");
    }
    assert!(PackageSystemName::parse("own-files").is_ok());
}

#[test]
fn a_session_person_has_no_control_character() {
    assert!(SessionPerson::parse("Alice Example").is_ok());
    assert!(SessionPerson::parse("a\nb").is_err());
    assert!(SessionPerson::parse("").is_err());
}

#[test]
fn the_shipped_profile_table_is_valid_data() {
    let table = DistroProfiles::defaults();
    assert!(table.rows().len() >= 2);
    assert!(DistroProfiles::from_toml("not toml [").is_err());
    assert!(DistroProfiles::from_toml("[[profile]]\nname = \"x\"\n").is_err());
    assert_eq!(FACT_ID, "os-release.id");
}

#[test]
fn every_refusal_kind_has_its_own_stable_code() {
    use fs_kernel_os::OsRefusal;
    let rows = [
        (OsRefusal::forbidden("no"), "forbidden", None),
        (
            OsRefusal::unsupported("package.update", "none"),
            "unsupported",
            Some("package.update"),
        ),
        (OsRefusal::cannot_prove("blind"), "cannot-prove", None),
    ];
    for (refusal, code, capability) in rows {
        assert_eq!(refusal.code(), code);
        assert_eq!(refusal.kind().code(), code);
        assert_eq!(refusal.capability(), capability);
        assert!(refusal.to_string().starts_with(code));
    }
}
