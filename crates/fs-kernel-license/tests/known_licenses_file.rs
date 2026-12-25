//! The file of known licenses: every way it can be wrong gives no rows at all (the floor), never a partly filled table.

use fs_kernel_license::{KnownLicenses, KnownPolicies, LicenseKey, TableProblem};

fn row(id: &str) -> String {
    format!(
        "[[license]]\nid = \"{id}\"\nsource = \"https://example.org/x\"\nread_on = \"2026-12-25\"\nreproduce = true\ndistribute = true\nderive = true\ncommercialize = true\nkeep_private = true\nduties = [\"attribution\"]\n"
    )
}

fn key(text: &str) -> LicenseKey {
    LicenseKey::parse(text).expect("a license")
}

#[test]
fn a_file_that_does_not_read_gives_no_rows_at_all() {
    let good = row("MIT");
    let cases: [(String, TableProblem); 7] = [
        ("not toml [".to_owned(), TableProblem::Syntax),
        (String::new(), TableProblem::NoRows),
        (
            format!("{good}{}", row("MIT")),
            TableProblem::Duplicate { row: 2 },
        ),
        (
            format!("{good}{}extra = true\n", row("ISC")),
            TableProblem::UnknownColumn { row: 2 },
        ),
        (
            format!(
                "{good}{}",
                row("ISC").replace("duties = [\"attribution\"]\n", "")
            ),
            TableProblem::MissingColumn { row: 2 },
        ),
        (
            format!(
                "{good}{}",
                row("ISC").replace("derive = true", "derive = \"yes\"")
            ),
            TableProblem::WrongValue { row: 2 },
        ),
        (
            format!("{good}{}", row("MIT OR ISC")),
            TableProblem::BadId { row: 2 },
        ),
    ];
    for (text, problem) in cases {
        let table = KnownLicenses::from_text(&text);
        assert_eq!(table.problem(), Some(&problem), "{text}");
        assert!(
            table.is_empty(),
            "a partly filled table must not exist: {text}"
        );
        assert!(table.policy(&key("MIT")).is_none(), "{text}");
    }
    let bad_source = row("MIT").replace("https://example.org/x", "ftp://x");
    assert_eq!(
        KnownLicenses::from_text(&bad_source).problem(),
        Some(&TableProblem::BadSource { row: 1 })
    );
    let bad_day = row("MIT").replace("2026-12-25", "yesterday");
    assert_eq!(
        KnownLicenses::from_text(&bad_day).problem(),
        Some(&TableProblem::BadSource { row: 1 })
    );
}

#[test]
fn duties_are_a_list_of_words_of_the_closed_vocabulary() {
    for (bad, why) in [
        ("duties = [\"source-offer\"]", "an unknown word"),
        (
            "duties = [\"attribution\", \"attribution\"]",
            "a word twice",
        ),
        ("duties = \"attribution\"", "not a list"),
        ("duties = [1]", "not a word"),
    ] {
        let text = row("MIT").replace("duties = [\"attribution\"]", bad);
        let table = KnownLicenses::from_text(&text);
        assert_eq!(
            table.problem(),
            Some(&TableProblem::WrongValue { row: 1 }),
            "{why}"
        );
        assert!(table.is_empty(), "{why}");
    }
}

#[test]
fn a_row_that_may_reproduce_but_not_keep_private_is_wrong() {
    let text = row("MIT").replace("keep_private = true", "keep_private = false");
    let table = KnownLicenses::from_text(&text);
    assert_eq!(table.problem(), Some(&TableProblem::WrongValue { row: 1 }));
    assert!(table.is_empty());
}
