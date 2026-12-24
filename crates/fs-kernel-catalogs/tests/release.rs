//! The edges of the text of a release: 1 to 64 plain characters, a letter or digit first, equal means the same text.

use fs_kernel_catalogs::software::Release;
use fs_kernel_os::Version;

#[test]
fn a_plain_text_of_a_publisher_is_carried_as_written() {
    for text in [
        "1.2.3",
        "26.11_6",
        "1.2.3~rc1",
        "2.0+build-5",
        "a",
        "0",
        "1.0-rc.2",
    ] {
        assert_eq!(Release::new(text).expect(text).as_str(), text);
    }
}

#[test]
fn the_length_runs_from_1_to_64() {
    assert!(Release::new(&"1".repeat(64)).is_some());
    assert!(Release::new(&"1".repeat(65)).is_none());
    assert!(Release::new("").is_none());
    assert!(Release::new("   ").is_none());
}

#[test]
fn the_first_character_is_a_letter_or_a_digit() {
    for bad in [".1", "_1", "~1", "+1", "-1"] {
        assert!(Release::new(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_character_outside_the_plain_set_is_refused() {
    for bad in [
        "1 2", "1/2", "1\\2", "1:2", "1\n2", "é1", "1\u{0}", "1*", "../1",
    ] {
        assert!(Release::new(bad).is_none(), "{bad:?}");
    }
}

#[test]
fn space_around_the_text_is_cut_and_the_same_text_is_equal() {
    let cut = Release::new("  1.2.3\n").expect("trimmed");
    assert_eq!(cut.as_str(), "1.2.3");
    assert_eq!(cut, Release::new("1.2.3").expect("plain"));
    assert_ne!(cut, Release::new("1.2.3.0").expect("plain"));
}

#[test]
fn only_the_canonical_scheme_of_our_packages_is_strict() {
    let strict = |text: &str| Release::new(text).expect(text).strict();
    assert_eq!(strict("1.2.3"), Some(Version::new(1, 2, 3)));
    assert_eq!(strict("01.2.3"), None);
    assert_eq!(strict("1.+2.3"), None);
    assert_eq!(strict("26.11_6"), None);
}

#[test]
fn a_strict_version_makes_a_release_that_reads_back_the_same() {
    let version = Version::new(4, 5, 6);
    let release = Release::from(version);
    assert_eq!(release.as_str(), "4.5.6");
    assert_eq!(release.strict(), Some(version));
}
