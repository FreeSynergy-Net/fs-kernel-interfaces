//! `Version::parse` reads only the canonical text of a version: digits, no sign, no leading zero, and what it reads
//! comes back the same through `Display`.

use fs_kernel_os::{Pre, Stage, Version};

#[test]
fn a_plain_and_a_pre_release_version_parse() {
    assert_eq!(Version::parse("1.2.3"), Some(Version::new(1, 2, 3)));
    assert_eq!(Version::parse("0.0.0"), Some(Version::new(0, 0, 0)));
    assert_eq!(
        Version::parse("1.2.3-rc.2"),
        Some(Version(1, 2, 3, Some(Pre(Stage::Rc, 2))))
    );
    assert_eq!(
        Version::parse("1.2.3~beta"),
        Some(Version(1, 2, 3, Some(Pre(Stage::Beta, 0))))
    );
}

#[test]
fn a_sign_or_a_leading_zero_is_refused() {
    for text in [
        "1.+2.3",
        "+1.2.3",
        "1.2.+3",
        "01.2.3",
        "1.02.3",
        "1.2.03",
        "00.0.0",
        "1.2.3-rc.+2",
        "1.2.3-rc.02",
        "-1.2.3",
    ] {
        assert_eq!(Version::parse(text), None, "{text}");
    }
}

#[test]
fn other_shapes_are_refused() {
    for text in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "1..3",
        "1.2.",
        ".1.2",
        " 1.2.3",
        "1.2.3 ",
        "1.2.x",
        "1.2.3-gamma.1",
        "1.2.3-rc.",
        "1.2.3-rc.1.1",
        "99999999999999999999.0.0",
    ] {
        assert_eq!(Version::parse(text), None, "{text:?}");
    }
}

#[test]
fn what_parses_reads_back_the_same_through_display() {
    for text in [
        "0.0.0",
        "1.2.3",
        "10.20.30",
        "1.2.3-alpha.1",
        "1.2.3-rc.10",
        "1.2.3~beta",
    ] {
        let version = Version::parse(text).expect(text);
        assert_eq!(
            Version::parse(&version.to_string()),
            Some(version),
            "{text}"
        );
    }
    assert_eq!(
        Version::parse("1.2.3-rc.2").unwrap().to_string(),
        "1.2.3-rc.2"
    );
}
