//! The name guard on its own: traversal and control characters are refused before any provider sees them.

use fs_kernel_storage::{Error, NameProblem, Revision, split_path, validate_name};

fn why(name: &str) -> NameProblem {
    match validate_name(name) {
        Err(Error::InvalidName { reason, .. }) => reason,
        other => panic!("{name:?} was accepted or wrongly refused: {other:?}"),
    }
}

#[test]
fn refuses_what_could_escape_or_hide() {
    assert_eq!(why(""), NameProblem::Empty);
    assert_eq!(why(".."), NameProblem::Dot);
    assert_eq!(why("a/b"), NameProblem::Separator);
    assert_eq!(why("a\\b"), NameProblem::Separator);
    assert_eq!(why("a\0b"), NameProblem::Control);
    assert_eq!(why("a\u{9b}b"), NameProblem::Control);
    assert_eq!(why("gpj.\u{202E}exe"), NameProblem::Bidi);
    assert_eq!(why(&"x".repeat(256)), NameProblem::TooLong);
    assert_eq!(why(".fs-files"), NameProblem::Reserved);
}

#[test]
fn accepts_normal_names_and_paths() {
    assert!(validate_name("Bericht (2).pdf").is_ok());
    assert!(validate_name(&"x".repeat(255)).is_ok());
    assert!(validate_name("..hidden").is_ok());
    assert_eq!(split_path("a/b/c").unwrap(), ["a", "b", "c"]);
    assert_eq!(split_path("").unwrap(), Vec::<&str>::new());
    for bad in ["/a", "a//b", "a/../b", "a/."] {
        assert!(split_path(bad).is_err(), "{bad}");
    }
}

#[test]
fn problems_carry_type_and_status() {
    let e = Error::Forbidden {
        capability: "storage.read".into(),
    };
    assert_eq!(e.status(), 403);
    assert!(e.problem_type().ends_with("/storage/forbidden"));
    assert_eq!(Error::NameConflict { name: "x".into() }.status(), 409);
    let r = Error::RevisionConflict {
        current: Revision::new("abc").unwrap(),
    };
    assert_eq!(r.status(), 409);
    assert!(r.problem_type().ends_with("/storage/revision-conflict"));
    assert_ne!(
        r.problem_type(),
        Error::NameConflict { name: "x".into() }.problem_type()
    );
    assert_eq!(
        Error::Cycle(fs_kernel_storage::EntryId("x".into())).status(),
        508
    );
}

#[test]
fn entry_name_is_checked_once() {
    use fs_kernel_storage::EntryName;
    assert_eq!(
        EntryName::new("Bericht (2).pdf").unwrap().as_str(),
        "Bericht (2).pdf"
    );
    for bad in [
        "",
        ".",
        "..",
        "a/b",
        "a\\b",
        "x\0y",
        ".fs-files",
        "evil\u{202E}fdp",
    ] {
        assert!(EntryName::new(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn windows_unsafe_names_are_refused() {
    for bad in [
        "CON",
        "con",
        "PRN",
        "AUX",
        "NUL",
        "NUL.txt",
        "com1",
        "COM9.log",
        "LPT1",
        "lpt9.x",
        "COM0",
        "lpt0.txt",
        "COM\u{b9}",
        "COM\u{b2}.txt",
        "COM\u{b3}",
        "LPT\u{b9}",
        "lpt\u{b2}",
        "LPT\u{b3}.x",
        "CONIN$",
        "conout$",
        "CONIN$.txt",
        "a.",
        "a ",
        "a:b",
        "a*",
        "a?",
        "a\"b",
        "a<b",
        "a>b",
        "a|b",
    ] {
        match validate_name(bad) {
            Err(Error::InvalidName { reason, .. }) => {
                assert_eq!(reason, NameProblem::Windows, "{bad:?}");
            }
            other => panic!("{bad:?}: {other:?}"),
        }
    }
    for ok in [
        "COM10",
        "COM\u{b9}x",
        "CONIN",
        "console",
        "nul-x",
        "LPT",
        "Bericht (2).pdf",
    ] {
        assert!(validate_name(ok).is_ok(), "{ok:?}");
    }
}

/// The cases of the former kit rule `names.bad` (and its mutant `SkipNameCheck`): a bad name never becomes an
/// `EntryName`, so no provider can be handed one.
#[test]
fn entry_name_refuses_every_bad_name_of_the_former_kit_rule() {
    use fs_kernel_storage::EntryName;
    let long = "n".repeat(256);
    for bad in [
        "",
        ".",
        "..",
        "a/b",
        "a\\b",
        "../x",
        "x\0y",
        "x\u{7}",
        "x\u{85}",
        "evil\u{202E}fdp.exe",
        ".fs-files",
        long.as_str(),
    ] {
        assert!(
            matches!(EntryName::new(bad), Err(Error::InvalidName { .. })),
            "{bad:?}"
        );
    }
}
