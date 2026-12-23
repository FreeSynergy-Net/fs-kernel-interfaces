//! `Revision` and `StorageCaps` on their own: the guard of the opaque revision and the builders of the capability set.

use fs_kernel_storage::{Error, MAX_REVISION_BYTES, Revision, RevisionProblem, StorageCaps};

fn why(text: &str) -> RevisionProblem {
    match Revision::new(text) {
        Err(Error::InvalidRevision { reason }) => reason,
        other => panic!(
            "{} bytes were accepted or wrongly refused: {other:?}",
            text.len()
        ),
    }
}

#[test]
fn empty_is_refused() {
    assert_eq!(why(""), RevisionProblem::Empty);
}

#[test]
fn over_the_cap_is_refused_and_the_cap_itself_is_kept() {
    assert_eq!(
        why(&"a".repeat(MAX_REVISION_BYTES + 1)),
        RevisionProblem::TooLong
    );
    assert!(Revision::new(&"a".repeat(MAX_REVISION_BYTES)).is_ok());
}

#[test]
fn only_entity_tag_characters_are_kept() {
    for bad in [
        "a\rb",
        "a\nb",
        "a\0b",
        "a b",
        "a\"b",
        "\"quoted\"",
        "ünï",
        "tab\t",
        "\u{7f}",
    ] {
        assert_eq!(why(bad), RevisionProblem::NotPrintable, "{bad:?}");
    }
}

#[test]
fn round_trip_keeps_the_text_opaque() {
    for text in [
        "42",
        "W/etag-1",
        "0123abcd",
        "a~b!#$%&'()*+,-./:;<=>?@[\\]^_`{|}",
    ] {
        let r = Revision::new(text).expect("a revision");
        assert_eq!(r.as_str(), text);
        assert_eq!(r.to_string(), text);
        assert_eq!(Revision::try_from(text).as_ref(), Ok(&r));
    }
    assert_eq!(why_status(), 422);
}

fn why_status() -> u16 {
    Revision::new("").unwrap_err().status()
}

#[test]
fn caps_are_built_flag_by_flag() {
    let none = StorageCaps::none();
    assert!(!none.create && !none.replace && !none.range);
    let c = StorageCaps::none().with_replace(true).with_range(true);
    assert!(c.replace && c.range && !c.write);
    assert!(!c.with_replace(false).replace);
}
