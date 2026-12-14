//! The function sets (`data/function-sets.txt`): the shipped file reads, a kind sees the composed functions, a broken file
//! is refused as a whole.

use fs_kernel_interfaces::capabilities;
use fs_kernel_interfaces::function_sets::{self, FunctionSets};

fn words(sets: &FunctionSets, name: &str, version: u32) -> Vec<String> {
    sets.functions_of(name, version)
        .iter()
        .map(|f| f.word.clone())
        .collect()
}

fn codes(text: &str) -> Vec<&'static str> {
    FunctionSets::read(text)
        .expect_err("the file is refused")
        .iter()
        .map(|f| f.code)
        .collect()
}

#[test]
fn the_shipped_file_reads_and_every_set_is_a_capability_and_the_other_way_round() {
    let sets = FunctionSets::read(function_sets::SOURCE).expect("the shipped file is right");
    let names: Vec<&str> = sets.names().collect();
    assert!(names.contains(&"records") && names.contains(&"values"));
    for name in &names {
        assert!(
            capabilities::is_known(&function_sets::capability_of(name)),
            "{name} has no `set.` row in capabilities.txt"
        );
    }
    for row in capabilities::all().filter(|c| c.name.starts_with(function_sets::CAPABILITY_TOPIC)) {
        let set = &row.name[function_sets::CAPABILITY_TOPIC.len()..];
        assert!(
            sets.get(set).is_some(),
            "{} names no set of the file",
            row.name
        );
    }
}

#[test]
fn the_base_includes_reading_and_the_trash_changes_what_delete_means() {
    let sets = FunctionSets::shipped();
    assert_eq!(
        words(&sets, "records", 1),
        ["create", "delete", "get", "list", "search", "update"]
    );
    let plain = sets.functions_of("records", 1);
    let delete = plain.iter().find(|f| f.word == "delete").unwrap();
    assert_eq!(delete.reverts, None, "outside the trash a delete is final");
    let trash = sets.functions_of("records.trash", 1);
    let delete = trash.iter().find(|f| f.word == "delete").unwrap();
    assert_eq!(delete.reverts.as_deref(), Some("restore"));
    assert_eq!(delete.access, "delete");
    assert!(
        trash.iter().any(|f| f.word == "create"),
        "the trash includes the base"
    );
    assert!(sets.includes("records.trash", "records.read"));
    assert!(!sets.includes("records", "records.trash"));
    assert!(!sets.includes("records", "records"));
    assert_eq!(words(&sets, "no-such-set", 1), Vec::<String>::new());
}

#[test]
fn a_kind_at_an_older_version_does_not_see_the_newer_function() {
    let text = "a | 2 | - | - | - | -\na | 1 | one | read | - | -\na | 2 | two | write | - | -\n";
    let sets = FunctionSets::read(text).unwrap();
    assert_eq!(words(&sets, "a", 1), ["one"]);
    assert_eq!(words(&sets, "a", 2), ["one", "two"]);
}

#[test]
fn a_broken_file_is_refused_with_the_code_of_what_is_wrong() {
    let head = "a | 1 | - | - | - | -\n";
    assert_eq!(codes("a | 1 | - | - | -\n"), ["function-sets-line"]);
    assert_eq!(codes("a | x | - | - | - | -\n"), ["function-sets-line"]);
    assert_eq!(codes("a | 0 | - | - | - | -\n"), ["function-sets-line"]);
    assert_eq!(codes(&format!("{head}{head}")), ["function-sets-set-twice"]);
    assert_eq!(
        codes("a | 1 | one | read | - | -\n"),
        ["function-sets-no-head"]
    );
    assert_eq!(
        codes(&format!("{head}a | 1 | one | change | - | -\n")),
        ["function-sets-access"]
    );
    assert_eq!(
        codes(&format!("{head}a | 2 | one | read | - | -\n")),
        ["function-sets-newer-than-set"]
    );
    assert_eq!(
        codes(&format!(
            "{head}a | 1 | one | read | - | -\na | 1 | one | read | - | -\n"
        )),
        ["function-sets-word-twice"]
    );
    assert_eq!(
        codes(&format!("{head}a | 1 | one | write | gone | -\n")),
        ["function-sets-partner"]
    );
    assert_eq!(
        codes("a | 1 | - | - | - | b\n"),
        ["function-sets-unknown-include"]
    );
    assert_eq!(
        codes(&format!(
            "{head}b | 1 | - | - | - | -\na | 1 | one | read | - | -\nb | 1 | one | write | - | -\n"
        )),
        ["function-sets-word-two-accesses"]
    );
}

#[test]
fn a_set_that_includes_itself_by_a_way_round_is_refused() {
    let text = "a | 1 | - | - | - | b\nb | 1 | - | - | - | c\nc | 1 | - | - | - | a\n";
    let found = codes(text);
    assert!(
        !found.is_empty() && found.iter().all(|c| *c == "function-sets-cycle"),
        "{found:?}"
    );
    assert_eq!(codes("a | 1 | - | - | - | a\n"), ["function-sets-cycle"]);
}

#[test]
fn delete_goes_into_the_trash_unless_the_setting_says_otherwise() {
    const { assert!(function_sets::DELETE_INTO_TRASH_DEFAULT) };
    assert_eq!(
        function_sets::SETTING_DELETE_INTO_TRASH,
        "records.delete-into-trash"
    );
}

/// A includes B and C, B includes D; D and C both state `x`. Neither includes the other: refused, in both include orders.
#[test]
fn a_word_stated_by_two_included_sets_that_do_not_include_one_another_is_refused() {
    for includes in ["b, c", "c, b"] {
        let text = format!(
            "a | 1 | - | - | - | {includes}\nb | 1 | - | - | - | d\nc | 1 | - | - | - | -\nd | 1 | - | - | - | -\n\
             c | 1 | x | read | - | -\nd | 1 | x | read | - | -\n"
        );
        assert_eq!(codes(&text), ["function-sets-word-ambiguous"], "{includes}");
    }
}

/// The same diamond, but C includes D: C is the including one and wins, whatever the order of the includes.
#[test]
fn in_a_diamond_the_including_set_wins_whatever_the_order_of_the_includes() {
    for includes in ["b, c", "c, b"] {
        let text = format!(
            "a | 1 | - | - | - | {includes}\nb | 1 | - | - | - | d\nc | 1 | - | - | - | d\nd | 1 | - | - | - | -\n\
             c | 1 | x | write | y | -\nc | 1 | y | write | - | -\nd | 1 | x | write | - | -\n"
        );
        let sets = FunctionSets::read(&text).expect("one answer per word");
        let stated = sets.stated_of("a", 1);
        let (from, x) = stated.iter().find(|(_, f)| f.word == "x").unwrap();
        assert_eq!(
            (*from, x.reverts.as_deref()),
            ("c", Some("y")),
            "{includes}"
        );
        let (from, _) = sets.stated_of("b", 1)[0];
        assert_eq!(from, "d", "b does not include c");
    }
}
