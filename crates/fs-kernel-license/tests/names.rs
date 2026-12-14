//! The written form: SPDX expressions, keys and what they refuse.

use fs_kernel_license::{LicenseKey, LicenseName, LicenseProblem};

#[test]
fn an_expression_prints_as_written_and_reads_again() {
    for text in [
        "MIT",
        "MIT OR Apache-2.0",
        "Apache-2.0 AND MIT",
        "GPL-2.0-only WITH Classpath-exception-2.0",
    ] {
        let name = LicenseName::parse(text).expect("a license");
        assert_eq!(name.as_str(), text);
        assert_eq!(LicenseName::parse(name.as_str()).expect("again"), name);
    }
}

#[test]
fn a_dangling_operator_is_refused_with_a_named_problem() {
    assert!(matches!(
        LicenseName::parse("MIT OR"),
        Err(LicenseProblem::Syntax { .. })
    ));
    assert_eq!(LicenseName::parse("").err(), Some(LicenseProblem::Empty));
    assert!(matches!(
        LicenseName::parse("NOT-A-LICENSE"),
        Err(LicenseProblem::Syntax { .. })
    ));
}

#[test]
fn a_key_is_one_license_with_at_most_one_exception() {
    assert_eq!(
        LicenseKey::parse("GPL-2.0-only WITH Classpath-exception-2.0")
            .expect("a key")
            .to_string(),
        "GPL-2.0-only WITH Classpath-exception-2.0"
    );
    assert_eq!(
        LicenseKey::parse("MIT OR Apache-2.0").err(),
        Some(LicenseProblem::NotOneLicense)
    );
    let base = LicenseKey::parse("GPL-2.0-only WITH Classpath-exception-2.0").expect("a key");
    assert_eq!(
        base.without_exception(),
        Some(LicenseKey::parse("GPL-2.0-only").expect("a key"))
    );
    assert_eq!(
        LicenseKey::parse("MIT").expect("a key").without_exception(),
        None
    );
}

#[test]
fn our_own_names_are_license_refs() {
    assert!(LicenseName::parse("LicenseRef-fs-unstated").is_ok());
}
